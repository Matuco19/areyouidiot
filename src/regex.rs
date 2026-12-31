//! the engine parses a pattern into a small instruction program and runs it with a Thompson NFA / Pike VM; matching is linear in the input length for typical patterns, never backtracks exponentially, and supports captures
use std::rc::Rc;

const MAX_PATTERN_CHARS: usize = 100_000;
const MAX_REPEAT: u32 = 1_000;
const MAX_DEPTH: usize = 200;
const MAX_PROGRAM: usize = 250_000;
const UNMATCHED: usize = usize::MAX;

#[derive(Clone, Copy, Default, Debug)]
struct Flags {
    case_insensitive: bool,
    multiline: bool,
    dot_all: bool,
}

#[derive(Clone, Copy, Debug)]
enum Anchor {
    Start { multiline: bool },
    End { multiline: bool },
    AbsStart,
    AbsEnd,
    WordBoundary,
    NotWordBoundary,
}

#[inline]
fn next_char(text: &str, pos: usize) -> Option<char> {
    text.get(pos..).and_then(|rest| rest.chars().next())
}

#[inline]
fn prev_char(text: &str, pos: usize) -> Option<char> {
    text.get(..pos).and_then(|head| head.chars().next_back())
}

#[inline]
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[inline]
fn is_word_before(text: &str, pos: usize) -> bool {
    prev_char(text, pos).map_or(false, is_word_char)
}

#[inline]
fn is_word_at(text: &str, pos: usize) -> bool {
    next_char(text, pos).map_or(false, is_word_char)
}

impl Anchor {
    fn matches(&self, text: &str, pos: usize) -> bool {
        match self {
            Anchor::Start { multiline } => {
                pos == 0 || (*multiline && prev_char(text, pos) == Some('\n'))
            }
            Anchor::End { multiline } => {
                pos == text.len() || (*multiline && next_char(text, pos) == Some('\n'))
            }
            Anchor::AbsStart => pos == 0,
            Anchor::AbsEnd => pos == text.len(),
            Anchor::WordBoundary => is_word_before(text, pos) != is_word_at(text, pos),
            Anchor::NotWordBoundary => is_word_before(text, pos) == is_word_at(text, pos),
        }
    }
}

#[derive(Clone, Debug)]
enum ClassAtom {
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
}

impl ClassAtom {
    fn matches(&self, c: char) -> bool {
        match self {
            ClassAtom::Range(a, b) => *a <= c && c <= *b,
            ClassAtom::Digit(neg) => c.is_numeric() != *neg,
            ClassAtom::Word(neg) => is_word_char(c) != *neg,
            ClassAtom::Space(neg) => c.is_whitespace() != *neg,
        }
    }
}

#[derive(Clone, Debug)]
struct CharClass {
    items: Vec<ClassAtom>,
    negated: bool,
    case_insensitive: bool,
}

impl CharClass {
    fn raw_matches(items: &[ClassAtom], c: char) -> bool {
        items.iter().any(|atom| atom.matches(c))
    }

    fn matches(&self, c: char) -> bool {
        let mut hit = Self::raw_matches(&self.items, c);
        if !hit && self.case_insensitive {
            let lower = c.to_ascii_lowercase();
            if lower != c {
                hit = Self::raw_matches(&self.items, lower);
            }
            if !hit {
                let upper = c.to_ascii_uppercase();
                if upper != c {
                    hit = Self::raw_matches(&self.items, upper);
                }
            }
            if !hit && !c.is_ascii() {
                for variant in c.to_lowercase() {
                    if variant != c && Self::raw_matches(&self.items, variant) {
                        hit = true;
                        break;
                    }
                }
            }
            if !hit && !c.is_ascii() {
                for variant in c.to_uppercase() {
                    if variant != c && Self::raw_matches(&self.items, variant) {
                        hit = true;
                        break;
                    }
                }
            }
        }
        hit != self.negated
    }
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char {
        c: char,
        case_insensitive: bool,
    },
    Any {
        dot_all: bool,
    },
    Class(CharClass),
    Anchor(Anchor),
    Concat(Vec<Node>),
    Alt(Vec<Node>),
    Group {
        index: Option<usize>,
        node: Box<Node>,
    },
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        lazy: bool,
    },
}

#[derive(Clone, Debug)]
enum Inst {
    Char { c: char, case_insensitive: bool },
    Any { dot_all: bool },
    Class(CharClass),
    Anchor(Anchor),
    Save(usize),
    Split(usize, usize),
    Jmp(usize),
    Match,
}

pub struct Regex {
    prog: Vec<Inst>,
    group_count: usize,
}

#[derive(Clone, Debug)]
pub struct Match {
    /// all capture spans; ind 0 is the whole match; ind 1.. are groups
    spans: Vec<Option<(usize, usize)>>,
}

impl Match {
    #[inline]
    pub fn start(&self) -> usize {
        self.spans[0].map(|(s, _)| s).unwrap_or(0)
    }
    #[inline]
    pub fn end(&self) -> usize {
        self.spans[0].map(|(_, e)| e).unwrap_or(0)
    }

    #[inline]
    pub fn text<'a>(&self, text: &'a str) -> &'a str {
        &text[self.start()..self.end()]
    }

    pub fn group<'a>(&self, text: &'a str, index: usize) -> Option<&'a str> {
        self.spans
            .get(index)
            .and_then(|span| *span)
            .map(|(s, e)| &text[s..e])
    }

    pub fn group_count(&self) -> usize {
        self.spans.len().saturating_sub(1)
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    flags: Flags,
    group_count: usize,
}

impl Parser {
    fn parse(mut self, full: bool) -> Result<Regex, String> {
        let node = self.parse_alt(0)?;
        if self.pos < self.chars.len() {
            return Err("unmatched ')' in pattern".to_string());
        }
        let mut prog = Vec::new();
        prog.push(Inst::Save(0));
        compile_node(&node, &mut prog)?;
        if full {
            prog.push(Inst::Anchor(Anchor::AbsEnd));
        }
        prog.push(Inst::Save(1));
        prog.push(Inst::Match);
        Ok(Regex {
            prog,
            group_count: self.group_count,
        })
    }

    fn new(pattern: &str) -> Result<Parser, String> {
        let chars: Vec<char> = pattern.chars().collect();
        if chars.len() > MAX_PATTERN_CHARS {
            return Err(format!(
                "pattern is too long (limit {} characters)",
                MAX_PATTERN_CHARS
            ));
        }
        Ok(Parser {
            chars,
            pos: 0,
            flags: Flags::default(),
            group_count: 0,
        })
    }

    #[inline]
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    #[inline]
    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    #[inline]
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    fn parse_hex(&mut self, digits: usize) -> Result<char, String> {
        let mut value: u32 = 0;
        for _ in 0..digits {
            let Some(c) = self.bump() else {
                return Err("incomplete hex escape".to_string());
            };
            let Some(d) = c.to_digit(16) else {
                return Err(format!("invalid hex digit '{}' in escape", c));
            };
            value = value * 16 + d;
        }
        char::from_u32(value).ok_or_else(|| "hex escape is not a valid character".to_string())
    }

    fn parse_unicode_escape(&mut self) -> Result<char, String> {
        if self.peek() == Some('{') {
            self.bump();
            let mut value: u32 = 0;
            let mut any = false;
            loop {
                match self.bump() {
                    Some('}') => break,
                    Some(c) => {
                        let Some(d) = c.to_digit(16) else {
                            return Err(format!("invalid unicode escape digit '{}'", c));
                        };
                        any = true;
                        value = value
                            .checked_mul(16)
                            .and_then(|v| v.checked_add(d))
                            .ok_or_else(|| "unicode escape is too large".to_string())?;
                        if value > 0x10FFFF {
                            return Err("unicode escape is out of range".to_string());
                        }
                    }
                    None => return Err("unterminated unicode escape".to_string()),
                }
            }
            if !any {
                return Err("empty unicode escape".to_string());
            }
            char::from_u32(value)
                .ok_or_else(|| "unicode escape is not a valid character".to_string())
        } else {
            self.parse_hex(4)
        }
    }

    fn parse_escape_node(&mut self) -> Result<Node, String> {
        self.bump(); // '\'
        let Some(c) = self.bump() else {
            return Err("trailing backslash in pattern".to_string());
        };
        let node = match c {
            'd' => Node::Class(CharClass {
                items: vec![ClassAtom::Digit(false)],
                negated: false,
                case_insensitive: false,
            }),
            'D' => Node::Class(CharClass {
                items: vec![ClassAtom::Digit(true)],
                negated: false,
                case_insensitive: false,
            }),
            'w' => Node::Class(CharClass {
                items: vec![ClassAtom::Word(false)],
                negated: false,
                case_insensitive: false,
            }),
            'W' => Node::Class(CharClass {
                items: vec![ClassAtom::Word(true)],
                negated: false,
                case_insensitive: false,
            }),
            's' => Node::Class(CharClass {
                items: vec![ClassAtom::Space(false)],
                negated: false,
                case_insensitive: false,
            }),
            'S' => Node::Class(CharClass {
                items: vec![ClassAtom::Space(true)],
                negated: false,
                case_insensitive: false,
            }),
            'b' => Node::Anchor(Anchor::WordBoundary),
            'B' => Node::Anchor(Anchor::NotWordBoundary),
            'A' => Node::Anchor(Anchor::AbsStart),
            'z' | 'Z' => Node::Anchor(Anchor::AbsEnd),
            'n' => Node::Char {
                c: '\n',
                case_insensitive: false,
            },
            'r' => Node::Char {
                c: '\r',
                case_insensitive: false,
            },
            't' => Node::Char {
                c: '\t',
                case_insensitive: false,
            },
            'f' => Node::Char {
                c: '\u{000C}',
                case_insensitive: false,
            },
            'v' => Node::Char {
                c: '\u{000B}',
                case_insensitive: false,
            },
            '0' => Node::Char {
                c: '\0',
                case_insensitive: false,
            },
            'a' => Node::Char {
                c: '\u{0007}',
                case_insensitive: false,
            },
            'x' => Node::Char {
                c: self.parse_hex(2)?,
                case_insensitive: false,
            },
            'u' => Node::Char {
                c: self.parse_unicode_escape()?,
                case_insensitive: false,
            },
            '1'..='9' => {
                return Err("backreferences are not supported".to_string());
            }
            other => Node::Char {
                c: other,
                case_insensitive: self.flags.case_insensitive,
            },
        };
        Ok(node)
    }

    fn parse_uint(&mut self) -> Result<Option<u32>, String> {
        let start = self.pos;
        let mut value: u64 = 0;
        while let Some(c) = self.peek() {
            if let Some(d) = c.to_digit(10) {
                self.bump();
                value = value.saturating_mul(10).saturating_add(d as u64);
                if value > u32::MAX as u64 {
                    return Err("repeat count is too large".to_string());
                }
            } else {
                break;
            }
        }
        if self.pos == start {
            Ok(None)
        } else {
            Ok(Some(value as u32))
        }
    }

    fn parse_quantifier(&mut self) -> Result<Option<(u32, Option<u32>, bool)>, String> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.bump();
                (0, None)
            }
            Some('+') => {
                self.bump();
                (1, None)
            }
            Some('?') => {
                self.bump();
                (0, Some(1))
            }
            Some('{') => {
                let save = self.pos;
                self.bump();
                let Some(min) = self.parse_uint()? else {
                    self.pos = save;
                    return Ok(None);
                };
                let max = if self.peek() == Some(',') {
                    self.bump();
                    if self.peek() == Some('}') {
                        None
                    } else {
                        match self.parse_uint()? {
                            Some(n) => Some(n),
                            None => {
                                self.pos = save;
                                return Ok(None);
                            }
                        }
                    }
                } else {
                    Some(min)
                };
                if self.peek() != Some('}') {
                    self.pos = save;
                    return Ok(None);
                }
                self.bump();
                if let Some(top) = max {
                    if min > top {
                        return Err("repeat minimum is greater than maximum".to_string());
                    }
                }
                if min > MAX_REPEAT || max.map_or(false, |n| n > MAX_REPEAT) {
                    return Err(format!("repeat count is too large (limit {})", MAX_REPEAT));
                }
                (min, max)
            }
            _ => return Ok(None),
        };
        let lazy = if self.peek() == Some('?') {
            self.bump();
            true
        } else {
            false
        };
        Ok(Some((min, max, lazy)))
    }

    fn parse_class_piece(&mut self) -> Result<ClassPiece, String> {
        let Some(c) = self.bump() else {
            return Err("unterminated character class".to_string());
        };
        if c != '\\' {
            return Ok(ClassPiece::Char(c));
        }
        let Some(esc) = self.bump() else {
            return Err("trailing backslash in character class".to_string());
        };
        let piece = match esc {
            'd' => ClassPiece::Atom(ClassAtom::Digit(false)),
            'D' => ClassPiece::Atom(ClassAtom::Digit(true)),
            'w' => ClassPiece::Atom(ClassAtom::Word(false)),
            'W' => ClassPiece::Atom(ClassAtom::Word(true)),
            's' => ClassPiece::Atom(ClassAtom::Space(false)),
            'S' => ClassPiece::Atom(ClassAtom::Space(true)),
            'b' => ClassPiece::Char('\u{0008}'),
            'n' => ClassPiece::Char('\n'),
            'r' => ClassPiece::Char('\r'),
            't' => ClassPiece::Char('\t'),
            'f' => ClassPiece::Char('\u{000C}'),
            'v' => ClassPiece::Char('\u{000B}'),
            '0' => ClassPiece::Char('\0'),
            'a' => ClassPiece::Char('\u{0007}'),
            'x' => ClassPiece::Char(self.parse_hex(2)?),
            'u' => ClassPiece::Char(self.parse_unicode_escape()?),
            other => ClassPiece::Char(other),
        };
        Ok(piece)
    }

    fn parse_group_name(&mut self) -> Result<(), String> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c == '>' {
                if self.pos == start {
                    return Err("capture group name cannot be empty".to_string());
                }
                self.bump();
                return Ok(());
            }
            if !(c.is_alphanumeric() || c == '_') {
                return Err(format!("invalid character '{}' in group name", c));
            }
            self.bump();
        }
        Err("unterminated group name".to_string())
    }

    fn expect_close(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(')') => Ok(()),
            _ => Err("missing ')' in pattern".to_string()),
        }
    }

    fn parse_class(&mut self) -> Result<CharClass, String> {
        self.bump();
        let negated = if self.peek() == Some('^') {
            self.bump();
            true
        } else {
            false
        };
        let mut items = Vec::new();
        let mut first = true;
        loop {
            match self.peek() {
                None => return Err("unterminated character class".to_string()),
                Some(']') if !first => {
                    self.bump();
                    break;
                }
                _ => {}
            }
            first = false;
            let start = self.parse_class_piece()?;
            match start {
                ClassPiece::Atom(atom) => items.push(atom),
                ClassPiece::Char(c) => {
                    let is_range = self.peek() == Some('-')
                        && self.peek_at(1).is_some()
                        && self.peek_at(1) != Some(']');
                    if is_range {
                        self.bump();
                        match self.parse_class_piece()? {
                            ClassPiece::Char(end) => {
                                if end < c {
                                    return Err(format!(
                                        "character class range '{}-{}' is reversed",
                                        c, end
                                    ));
                                }
                                items.push(ClassAtom::Range(c, end));
                            }
                            ClassPiece::Atom(_) => {
                                return Err(
                                    "character class ranges cannot end with an escape class"
                                        .to_string(),
                                );
                            }
                        }
                    } else {
                        items.push(ClassAtom::Range(c, c));
                    }
                }
            }
        }
        Ok(CharClass {
            items,
            negated,
            case_insensitive: self.flags.case_insensitive,
        })
    }

    fn parse_alt(&mut self, depth: usize) -> Result<Node, String> {
        let mut alternatives = vec![self.parse_concat(depth)?];
        while self.peek() == Some('|') {
            self.bump();
            alternatives.push(self.parse_concat(depth)?);
        }
        if alternatives.len() == 1 {
            Ok(alternatives.pop().unwrap())
        } else {
            Ok(Node::Alt(alternatives))
        }
    }

    fn parse_concat(&mut self, depth: usize) -> Result<Node, String> {
        let mut items: Vec<Node> = Vec::new();
        loop {
            match self.peek() {
                None | Some('|') | Some(')') => break,
                _ => {}
            }
            let Some(node) = self.parse_atom(depth)? else {
                continue;
            };
            let node = match self.parse_quantifier()? {
                Some((min, max, lazy)) => Node::Repeat {
                    node: Box::new(node),
                    min,
                    max,
                    lazy,
                },
                None => node,
            };
            items.push(node);
        }
        match items.len() {
            0 => Ok(Node::Empty),
            1 => Ok(items.pop().unwrap()),
            _ => Ok(Node::Concat(items)),
        }
    }

    fn parse_group(&mut self, depth: usize) -> Result<Option<Node>, String> {
        if depth + 1 > MAX_DEPTH {
            return Err(format!("pattern nesting is too deep (limit {})", MAX_DEPTH));
        }
        self.bump();
        let saved_flags = self.flags;
        if self.peek() == Some('?') {
            self.bump();
            match self.peek() {
                Some(':') => {
                    self.bump();
                    let inner = self.parse_alt(depth + 1)?;
                    self.expect_close()?;
                    self.flags = saved_flags;
                    return Ok(Some(Node::Group {
                        index: None,
                        node: Box::new(inner),
                    }));
                }
                Some('P') => {
                    self.bump();
                    if self.peek() != Some('<') {
                        return Err("expected '<' after '(?P'".to_string());
                    }
                    self.bump();
                    self.parse_group_name()?;
                    self.group_count += 1;
                    let index = self.group_count;
                    let inner = self.parse_alt(depth + 1)?;
                    self.expect_close()?;
                    self.flags = saved_flags;
                    return Ok(Some(Node::Group {
                        index: Some(index),
                        node: Box::new(inner),
                    }));
                }
                Some('<') => {
                    self.bump();
                    self.parse_group_name()?;
                    self.group_count += 1;
                    let index = self.group_count;
                    let inner = self.parse_alt(depth + 1)?;
                    self.expect_close()?;
                    self.flags = saved_flags;
                    return Ok(Some(Node::Group {
                        index: Some(index),
                        node: Box::new(inner),
                    }));
                }
                _ => {
                    let mut new_flags = self.flags;
                    let mut negating = false;
                    loop {
                        match self.peek() {
                            Some(':') | Some(')') => break,
                            None => return Err("unterminated group flag".to_string()),
                            Some(flag) => {
                                self.bump();
                                match flag {
                                    '-' => negating = true,
                                    'i' => new_flags.case_insensitive = !negating,
                                    'm' => new_flags.multiline = !negating,
                                    's' => new_flags.dot_all = !negating,
                                    other => {
                                        return Err(format!(
                                            "unsupported group flag '{}' (supported: i, m, s)",
                                            other
                                        ))
                                    }
                                }
                            }
                        }
                    }
                    if self.peek() == Some(':') {
                        self.bump();
                        self.flags = new_flags;
                        let inner = self.parse_alt(depth + 1)?;
                        self.expect_close()?;
                        self.flags = saved_flags;
                        Ok(Some(Node::Group {
                            index: None,
                            node: Box::new(inner),
                        }))
                    } else {
                        self.bump();
                        self.flags = new_flags;
                        Ok(None)
                    }
                }
            }
        } else {
            self.group_count += 1;
            let index = self.group_count;
            let inner = self.parse_alt(depth + 1)?;
            self.expect_close()?;
            self.flags = saved_flags;
            Ok(Some(Node::Group {
                index: Some(index),
                node: Box::new(inner),
            }))
        }
    }

    fn parse_atom(&mut self, depth: usize) -> Result<Option<Node>, String> {
        let Some(c) = self.peek() else {
            return Ok(None);
        };
        match c {
            '(' => self.parse_group(depth),
            '[' => {
                let class = self.parse_class()?;
                Ok(Some(Node::Class(class)))
            }
            '.' => {
                self.bump();
                Ok(Some(Node::Any {
                    dot_all: self.flags.dot_all,
                }))
            }
            '^' => {
                self.bump();
                Ok(Some(Node::Anchor(Anchor::Start {
                    multiline: self.flags.multiline,
                })))
            }
            '$' => {
                self.bump();
                Ok(Some(Node::Anchor(Anchor::End {
                    multiline: self.flags.multiline,
                })))
            }
            '\\' => self.parse_escape_node().map(Some),
            '*' | '+' | '?' => Err("nothing to repeat".to_string()),
            ')' => Err("unmatched ')' in pattern".to_string()),
            _ => {
                self.bump();
                Ok(Some(Node::Char {
                    c,
                    case_insensitive: self.flags.case_insensitive,
                }))
            }
        }
    }
}

enum ClassPiece {
    Char(char),
    Atom(ClassAtom),
}

fn compile_node(node: &Node, prog: &mut Vec<Inst>) -> Result<(), String> {
    if prog.len() > MAX_PROGRAM {
        return Err(format!(
            "pattern is too complex (limit {} instructions)",
            MAX_PROGRAM
        ));
    }
    match node {
        Node::Empty => {}
        Node::Char {
            c,
            case_insensitive,
        } => prog.push(Inst::Char {
            c: *c,
            case_insensitive: *case_insensitive,
        }),
        Node::Any { dot_all } => prog.push(Inst::Any { dot_all: *dot_all }),
        Node::Class(class) => prog.push(Inst::Class(class.clone())),
        Node::Anchor(anchor) => prog.push(Inst::Anchor(*anchor)),
        Node::Concat(items) => {
            for item in items {
                compile_node(item, prog)?;
            }
        }
        Node::Alt(alts) => {
            let mut end_jumps = Vec::new();
            let len = alts.len();
            for (i, alt) in alts.iter().enumerate() {
                if i + 1 < len {
                    let split = prog.len();
                    prog.push(Inst::Split(0, 0));
                    let first = prog.len();
                    compile_node(alt, prog)?;
                    let jump = prog.len();
                    prog.push(Inst::Jmp(0));
                    end_jumps.push(jump);
                    let second = prog.len();
                    prog[split] = Inst::Split(first, second);
                } else {
                    compile_node(alt, prog)?;
                }
            }
            let end = prog.len();
            for jump in end_jumps {
                prog[jump] = Inst::Jmp(end);
            }
        }
        Node::Group { index, node } => {
            if let Some(g) = index {
                prog.push(Inst::Save(2 * g));
                compile_node(node, prog)?;
                prog.push(Inst::Save(2 * g + 1));
            } else {
                compile_node(node, prog)?;
            }
        }
        Node::Repeat {
            node,
            min,
            max,
            lazy,
        } => {
            for _ in 0..*min {
                compile_node(node, prog)?;
            }
            match max {
                Some(top) => {
                    for _ in *min..*top {
                        let split = prog.len();
                        prog.push(Inst::Split(0, 0));
                        let body = prog.len();
                        compile_node(node, prog)?;
                        let after = prog.len();
                        prog[split] = if *lazy {
                            Inst::Split(after, body)
                        } else {
                            Inst::Split(body, after)
                        };
                    }
                }
                None => {
                    let split = prog.len();
                    prog.push(Inst::Split(0, 0));
                    let body = prog.len();
                    compile_node(node, prog)?;
                    prog.push(Inst::Jmp(split));
                    let after = prog.len();
                    prog[split] = if *lazy {
                        Inst::Split(after, body)
                    } else {
                        Inst::Split(body, after)
                    };
                }
            }
        }
    }
    if prog.len() > MAX_PROGRAM {
        return Err(format!(
            "pattern is too complex (limit {} instructions)",
            MAX_PROGRAM
        ));
    }
    Ok(())
}

type Caps = Rc<Vec<usize>>;

struct Thread {
    pc: usize,
    caps: Caps,
}

struct Vm {
    seen: Vec<u32>,
    gen: u32,
}

impl Vm {
    fn new(program_len: usize) -> Vm {
        Vm {
            seen: vec![0; program_len],
            gen: 0,
        }
    }
    #[inline]
    fn fresh_gen(&mut self) -> u32 {
        self.gen = self.gen.wrapping_add(1);
        if self.gen == 0 {
            self.seen.fill(0);
            self.gen = 1;
        }
        self.gen
    }

    fn add_thread(
        &mut self,
        prog: &[Inst],
        start_pc: usize,
        caps: Caps,
        pos: usize,
        text: &str,
        out: &mut Vec<Thread>,
    ) {
        let gen = self.gen;
        let mut stack: Vec<(usize, Caps)> = vec![(start_pc, caps)];
        while let Some((pc, caps)) = stack.pop() {
            if self.seen[pc] == gen {
                continue;
            }
            self.seen[pc] = gen;
            match &prog[pc] {
                Inst::Jmp(target) => stack.push((*target, caps)),
                Inst::Split(a, b) => {
                    stack.push((*b, caps.clone()));
                    stack.push((*a, caps));
                }
                Inst::Save(slot) => {
                    let mut next = caps;
                    Rc::make_mut(&mut next)[*slot] = pos;
                    stack.push((pc + 1, next));
                }
                Inst::Anchor(anchor) => {
                    if anchor.matches(text, pos) {
                        stack.push((pc + 1, caps));
                    }
                }
                _ => out.push(Thread { pc, caps }),
            }
        }
    }
}

#[inline]
fn chars_eq(a: char, b: char, case_insensitive: bool) -> bool {
    if a == b {
        return true;
    }
    if !case_insensitive {
        return false;
    }
    if a.is_ascii() && b.is_ascii() {
        return a.eq_ignore_ascii_case(&b);
    }
    let mut lower_a = a.to_lowercase();
    let mut lower_b = b.to_lowercase();
    loop {
        match (lower_a.next(), lower_b.next()) {
            (None, None) => return true,
            (x, y) if x == y => continue,
            _ => return false,
        }
    }
}

#[inline]
fn inst_matches(inst: &Inst, c: char) -> bool {
    match inst {
        Inst::Char {
            c: expected,
            case_insensitive,
        } => chars_eq(*expected, c, *case_insensitive),
        Inst::Any { dot_all } => *dot_all || c != '\n',
        Inst::Class(class) => class.matches(c),
        _ => false,
    }
}

impl Regex {
    pub fn compile(pattern: &str) -> Result<Regex, String> {
        Parser::new(pattern)?.parse(false)
    }

    pub fn compile_full(pattern: &str) -> Result<Regex, String> {
        Parser::new(pattern)?.parse(true)
    }

    fn run(&self, text: &str, start: usize, search: bool) -> Option<Match> {
        let prog = &self.prog;
        let slots = 2 * (self.group_count + 1);
        let start_caps: Caps = Rc::new(vec![UNMATCHED; slots]);
        let mut vm = Vm::new(prog.len());
        let mut list: Vec<Thread> = Vec::new();
        let mut matched: Option<Caps> = None;
        let mut pos = start;

        loop {
            let spawn_start = if search {
                matched.is_none()
            } else {
                pos == start && list.is_empty()
            };
            if spawn_start {
                let gen = vm.fresh_gen();
                for thread in &list {
                    vm.seen[thread.pc] = gen;
                }
                vm.add_thread(prog, 0, start_caps.clone(), pos, text, &mut list);
            }

            let ch = next_char(text, pos);
            let next_pos = match ch {
                Some(c) => pos + c.len_utf8(),
                None => pos,
            };
            vm.fresh_gen();
            let mut next_list: Vec<Thread> = Vec::new();

            for thread in list.into_iter() {
                if matches!(prog[thread.pc], Inst::Match) {
                    matched = Some(thread.caps);
                    break;
                }
                if let Some(c) = ch {
                    if inst_matches(&prog[thread.pc], c) {
                        vm.add_thread(
                            prog,
                            thread.pc + 1,
                            thread.caps,
                            next_pos,
                            text,
                            &mut next_list,
                        );
                    }
                }
            }

            if ch.is_none() {
                break;
            }
            pos = next_pos;
            list = next_list;
            if list.is_empty() {
                if matched.is_some() || !search {
                    break;
                }
                if pos == text.len() {
                    // allow an empty match at the end of the txt
                    vm.fresh_gen();
                    vm.add_thread(prog, 0, start_caps.clone(), pos, text, &mut list);
                    if list.iter().any(|t| matches!(prog[t.pc], Inst::Match)) {
                        if let Some(t) =
                            list.into_iter().find(|t| matches!(prog[t.pc], Inst::Match))
                        {
                            matched = Some(t.caps);
                        }
                    }
                    break;
                }
            }
        }

        let caps = matched?;
        let whole_start = caps[0];
        let whole_end = caps[1];
        if whole_start == UNMATCHED || whole_end == UNMATCHED {
            return None;
        }
        let mut spans = Vec::with_capacity(self.group_count + 1);
        spans.push(Some((whole_start, whole_end)));
        for g in 1..=self.group_count {
            let s = caps[2 * g];
            let e = caps[2 * g + 1];
            if s == UNMATCHED || e == UNMATCHED {
                spans.push(None);
            } else {
                spans.push(Some((s, e)));
            }
        }
        Some(Match { spans })
    }

    pub fn search_from(&self, text: &str, start: usize) -> Option<Match> {
        if start > text.len() || !text.is_char_boundary(start) {
            return None;
        }
        self.run(text, start, true)
    }

    pub fn search(&self, text: &str) -> Option<Match> {
        self.run(text, 0, true)
    }

    pub fn match_from_start(&self, text: &str) -> Option<Match> {
        self.run(text, 0, false)
    }

    pub fn find_all(&self, text: &str) -> Vec<Match> {
        let mut out = Vec::new();
        let mut pos = 0usize;
        loop {
            let Some(m) = self.search_from(text, pos) else {
                break;
            };
            let start = m.start();
            let end = m.end();
            out.push(m);
            if end == start {
                if end >= text.len() {
                    break;
                }
                match text[end..].chars().next() {
                    Some(c) => pos = end + c.len_utf8(),
                    None => break,
                }
            } else {
                pos = end;
            }
        }
        out
    }
}
