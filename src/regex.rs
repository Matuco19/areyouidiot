//! extremely wip

const MAX_PATTERN_CHARS: usize = 100_000;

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
    Char { c: char, case_insensitive: bool },
    Any { dot_all: bool },
    Class(CharClass),
    Anchor(Anchor),
    Concat(Vec<Node>),
    Alt(Vec<Node>),
    Group { index: Option<usize>, node: Box<Node> },
    Repeat { node: Box<Node>, min: u32, max: Option<u32>, lazy: bool },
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
}