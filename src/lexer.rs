use crate::bigint::BigInt;

#[derive(Clone, Debug, PartialEq)]
pub enum StrSeg {
    Lit(String),
    Expr { src: String, spec: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Int(i64),
    Float(f64),
    Big(BigInt),
    Str(Vec<StrSeg>),

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    DotDotDot,

    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    SlashSlashEq,
    PercentEq,
    StarStarEq,

    EqEq,
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    SlashSlash,
    Percent,
    StarStar,
    Bang,
    AmpAmp,
    PipePipe,
    Amp,
    Pipe,
    Caret,
    Tilde,
    LtLt,
    GtGt,

    Newline,
    Eof,

    Import,
    As,
    If,
    Elif,
    Else,
    For,
    In,
    While,
    Unless,
    Try,
    Catch,
    Finally,
    Fn,
    Class,
    Return,
    Break,
    Continue,
    True,
    False,
    Null,
    And,
    Or,
    Not,
    Match,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
    pub glued: bool,
}

#[derive(Clone, Debug)]
pub struct LexError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
    pub incomplete: bool,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    last_end: usize,
}

impl Lexer {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn err(&self, msg: impl Into<String>) -> LexError {
        LexError {
            msg: msg.into(),
            line: self.line,
            col: self.col,
            incomplete: false,
        }
    }

    fn lex_operator(&mut self) -> Result<TokenKind, LexError> {
        let c = self.advance().unwrap();
        let two = |this: &mut Self, want: char| -> bool {
            if this.peek() == Some(want) {
                this.advance();
                true
            } else {
                false
            }
        };
        let kind = match c {
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '.' => {
                if two(self, '.') {
                    if two(self, '.') {
                        TokenKind::DotDotDot
                    } else {
                        return Err(self.err("unexpected '..'"));
                    }
                } else {
                    TokenKind::Dot
                }
            }
            '~' => TokenKind::Tilde,
            '?' => return Err(self.err("unexpected character '?'")),
            '@' => return Err(self.err("unexpected character '@'")),
            '+' => {
                if two(self, '=') {
                    TokenKind::PlusEq
                } else {
                    TokenKind::Plus
                }
            }
            '-' => {
                if two(self, '=') {
                    TokenKind::MinusEq
                } else {
                    TokenKind::Minus
                }
            }
            '*' => {
                if two(self, '*') {
                    if two(self, '=') {
                        TokenKind::StarStarEq
                    } else {
                        TokenKind::StarStar
                    }
                } else if two(self, '=') {
                    TokenKind::StarEq
                } else {
                    TokenKind::Star
                }
            }
            '/' => {
                if two(self, '/') {
                    if two(self, '=') {
                        TokenKind::SlashSlashEq
                    } else {
                        TokenKind::SlashSlash
                    }
                } else if two(self, '=') {
                    TokenKind::SlashEq
                } else {
                    TokenKind::Slash
                }
            }
            '%' => {
                if two(self, '=') {
                    TokenKind::PercentEq
                } else {
                    TokenKind::Percent
                }
            }
            '=' => {
                if two(self, '=') {
                    TokenKind::EqEq
                } else {
                    TokenKind::Eq
                }
            }
            '!' => {
                if two(self, '=') {
                    TokenKind::BangEq
                } else {
                    TokenKind::Bang
                }
            }
            '<' => {
                if two(self, '=') {
                    TokenKind::Le
                } else if two(self, '<') {
                    TokenKind::LtLt
                } else {
                    TokenKind::Lt
                }
            }
            '>' => {
                if two(self, '=') {
                    TokenKind::Ge
                } else if two(self, '>') {
                    TokenKind::GtGt
                } else {
                    TokenKind::Gt
                }
            }
            '&' => {
                if two(self, '&') {
                    TokenKind::AmpAmp
                } else {
                    TokenKind::Amp
                }
            }
            '|' => {
                if two(self, '|') {
                    TokenKind::PipePipe
                } else {
                    TokenKind::Pipe
                }
            }
            '^' => TokenKind::Caret,
            _ => return Err(self.err(format!("unexpected character '{}'", c))),
        };
        Ok(kind)
    }

    fn lex_digits(&mut self, radix: u32, out: &mut String, line: usize) -> Result<(), LexError> {
        let mut prev_digit = false;
        loop {
            match self.peek() {
                Some(ch) if ch.is_digit(radix) => {
                    out.push(ch);
                    self.advance();
                    prev_digit = true;
                }
                Some('_') => {
                    let next_ok = matches!(self.peek_at(1), Some(n) if n.is_digit(radix));
                    if !prev_digit || !next_ok {
                        return Err(LexError {
                            msg: "invalid underscore in number literal (use a single '_' between digits)".into(),
                            line,
                            col: self.col,
                            incomplete: false,
                        });
                    }
                    self.advance();
                    prev_digit = false;
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn push_escaped(&mut self, out: &mut String, line: usize) -> Result<(), LexError> {
        let Some(esc) = self.advance() else {
            return Err(LexError {
                msg: "unterminated escape sequence".into(),
                line,
                col: self.col,
                incomplete: true,
            });
        };
        match esc {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            '$' => out.push('$'),
            'e' => out.push('\u{1b}'),
            'x' => {
                let mut v = 0u32;
                for _ in 0..2 {
                    let Some(ch) = self.advance() else {
                        return Err(LexError {
                            msg: "unterminated \\x escape".into(),
                            line,
                            col: self.col,
                            incomplete: true,
                        });
                    };
                    let d = ch.to_digit(16).ok_or_else(|| LexError {
                        msg: "invalid \\x escape (expected two hex digits)".into(),
                        line,
                        col: self.col,
                        incomplete: false,
                    })?;
                    v = v * 16 + d;
                }
                if let Some(ch) = char::from_u32(v) {
                    out.push(ch);
                }
            }
            'u' => {
                if self.peek() == Some('{') {
                    self.advance();
                    let mut hex = String::new();
                    loop {
                        let Some(ch) = self.advance() else {
                            return Err(LexError {
                                msg: "unterminated \\u{...} escape".into(),
                                line,
                                col: self.col,
                                incomplete: true,
                            });
                        };
                        if ch == '}' {
                            break;
                        }
                        hex.push(ch);
                    }
                    let v = u32::from_str_radix(&hex, 16)
                        .ok()
                        .and_then(char::from_u32)
                        .ok_or_else(|| LexError {
                            msg: "invalid unicode escape".into(),
                            line,
                            col: self.col,
                            incomplete: false,
                        })?;
                    out.push(v);
                } else {
                    let read4 = |this: &mut Self| -> Result<u32, LexError> {
                        let mut v = 0u32;
                        for _ in 0..4 {
                            let Some(ch) = this.advance() else {
                                return Err(LexError {
                                    msg: "unterminated \\u escape".into(),
                                    line,
                                    col: this.col,
                                    incomplete: true,
                                });
                            };
                            let d = ch.to_digit(16).ok_or_else(|| LexError {
                                msg: "invalid \\u escape (expected four hex digits)".into(),
                                line,
                                col: this.col,
                                incomplete: false,
                            })?;
                            v = v * 16 + d;
                        }
                        Ok(v)
                    };
                    let hi = read4(self)?;
                    let code = if (0xD800..=0xDBFF).contains(&hi) {
                        if self.peek() == Some('\\') && self.peek_at(1) == Some('u') {
                            self.advance();
                            self.advance();
                            let lo = read4(self)?;
                            if (0xDC00..=0xDFFF).contains(&lo) {
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                return Err(LexError {
                                    msg: "invalid unicode surrogate pair".into(),
                                    line,
                                    col: self.col,
                                    incomplete: false,
                                });
                            }
                        } else {
                            return Err(LexError {
                                msg: "unpaired unicode surrogate".into(),
                                line,
                                col: self.col,
                                incomplete: false,
                            });
                        }
                    } else {
                        hi
                    };
                    let ch = char::from_u32(code).ok_or_else(|| LexError {
                        msg: "invalid unicode code point".into(),
                        line,
                        col: self.col,
                        incomplete: false,
                    })?;
                    out.push(ch);
                }
            }
            other => out.push(other),
        }
        Ok(())
    }

    #[allow(clippy::unnecessary_unwrap)]
    fn scan_interpolation(
        &mut self,
        string_line: usize,
    ) -> Result<(String, Option<String>), LexError> {
        let mut src = String::new();
        let mut depth = 1usize;
        let mut in_quote: Option<char> = None;
        let mut spec: Option<String> = None;
        let mut parens = 0usize;
        let mut brackets = 0usize;
        loop {
            let Some(c) = self.advance() else {
                return Err(LexError {
                    msg: "unterminated ${...} interpolation in string".into(),
                    line: string_line,
                    col: self.col,
                    incomplete: true,
                });
            };
            if spec.is_some() {
                if c == '}' {
                    return Ok((src, spec));
                }
                spec.as_mut().unwrap().push(c);
                continue;
            }
            if let Some(q) = in_quote {
                src.push(c);
                if c == '\\' {
                    if let Some(n) = self.advance() {
                        src.push(n);
                    }
                } else if c == q {
                    in_quote = None;
                }
                continue;
            }
            match c {
                '"' | '\'' => {
                    in_quote = Some(c);
                    src.push(c);
                }
                '(' => {
                    parens += 1;
                    src.push(c);
                }
                ')' => {
                    parens = parens.saturating_sub(1);
                    src.push(c);
                }
                '[' => {
                    brackets += 1;
                    src.push(c);
                }
                ']' => {
                    brackets = brackets.saturating_sub(1);
                    src.push(c);
                }
                '{' => {
                    depth += 1;
                    src.push(c);
                }
                ':' if depth == 1 && parens == 0 && brackets == 0 => {
                    spec = Some(String::new());
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok((src, None));
                    }
                    src.push(c);
                }
                _ => src.push(c),
            }
        }
    }

    fn lex_string(&mut self, quote: char, start_line: usize) -> Result<TokenKind, LexError> {
        self.advance(); // opening quote
        let mut segs: Vec<StrSeg> = Vec::new();
        let mut lit = String::new();
        loop {
            let line = self.line;
            let Some(c) = self.advance() else {
                return Err(LexError {
                    msg: "unterminated string literal".into(),
                    line: start_line,
                    col: self.col,
                    incomplete: true,
                });
            };
            if c == quote {
                if !lit.is_empty() {
                    segs.push(StrSeg::Lit(lit));
                }
                return Ok(TokenKind::Str(segs));
            }
            if c == '\\' {
                self.push_escaped(&mut lit, line)?;
            } else if c == '$' && self.peek() == Some('{') {
                self.advance();
                if !lit.is_empty() {
                    segs.push(StrSeg::Lit(std::mem::take(&mut lit)));
                }
                let (src, spec) = self.scan_interpolation(start_line)?;
                segs.push(StrSeg::Expr { src, spec });
            } else {
                lit.push(c);
            }
        }
    }

    fn lex_number(&mut self, line: usize) -> Result<TokenKind, LexError> {
        if self.peek() == Some('0') {
            if let Some(p) = self.peek_at(1) {
                let radix = match p {
                    'x' | 'X' => Some(16),
                    'b' | 'B' => Some(2),
                    'o' | 'O' => Some(8),
                    _ => None,
                };
                if let Some(radix) = radix {
                    self.advance();
                    self.advance();
                    let mut digits = String::new();
                    self.lex_digits(radix, &mut digits, line)?;
                    if digits.is_empty() {
                        return Err(LexError {
                            msg: format!("invalid base-{} integer literal", radix),
                            line,
                            col: self.col,
                            incomplete: false,
                        });
                    }
                    if matches!(self.peek(), Some('n') | Some('N')) {
                        self.advance();
                    }
                    if let Some(ch) = self.peek() {
                        if ch.is_ascii_alphanumeric() || ch == '_' {
                            return Err(LexError {
                                msg: format!(
                                    "invalid digit '{}' in base-{} integer literal",
                                    ch, radix
                                ),
                                line,
                                col: self.col,
                                incomplete: false,
                            });
                        }
                    }
                    let big = BigInt::parse_digits(&digits, radix).ok_or_else(|| LexError {
                        msg: "invalid integer literal".into(),
                        line,
                        col: self.col,
                        incomplete: false,
                    })?;
                    return Ok(match big.to_i64() {
                        Some(v) => TokenKind::Int(v),
                        None => TokenKind::Big(big),
                    });
                }
            }
        }

        let mut digits = String::new();
        self.lex_digits(10, &mut digits, line)?;

        let mut is_float = false;
        if self.peek() == Some('.') && matches!(self.peek_at(1), Some(c) if c.is_ascii_digit()) {
            is_float = true;
            digits.push('.');
            self.advance();
            self.lex_digits(10, &mut digits, line)?;
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            let next = self.peek_at(1);
            let exp_ok = matches!(next, Some(c) if c.is_ascii_digit())
                || (matches!(next, Some('_'))
                    && matches!(self.peek_at(2), Some(c) if c.is_ascii_digit()))
                || (matches!(next, Some('+') | Some('-'))
                    && (matches!(self.peek_at(2), Some(c) if c.is_ascii_digit())
                        || (self.peek_at(2) == Some('_')
                            && matches!(self.peek_at(3), Some(c) if c.is_ascii_digit()))));
            if exp_ok {
                is_float = true;
                digits.push('e');
                self.advance();
                if matches!(self.peek(), Some('+') | Some('-')) {
                    digits.push(self.advance().unwrap());
                }
                self.lex_digits(10, &mut digits, line)?;
            }
        }

        if is_float {
            if let Some(ch) = self.peek() {
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    return Err(LexError {
                        msg: format!("invalid suffix '{}' on floating point literal", ch),
                        line,
                        col: self.col,
                        incomplete: false,
                    });
                }
            }
            let value: f64 = digits.parse().map_err(|_| LexError {
                msg: format!("invalid floating point literal '{}'", digits),
                line,
                col: self.col,
                incomplete: false,
            })?;
            return Ok(TokenKind::Float(value));
        }

        let mut force_big = false;
        if matches!(self.peek(), Some('n') | Some('N')) {
            force_big = true;
            self.advance();
        }
        if let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                return Err(LexError {
                    msg: format!("invalid suffix on integer literal near '{}'", ch),
                    line,
                    col: self.col,
                    incomplete: false,
                });
            }
        }
        if !force_big {
            if let Ok(v) = digits.parse::<i64>() {
                return Ok(TokenKind::Int(v));
            }
        }
        let big = BigInt::parse_dec(&digits).ok_or_else(|| LexError {
            msg: "invalid integer literal".into(),
            line,
            col: self.col,
            incomplete: false,
        })?;
        Ok(TokenKind::Big(big))
    }

    fn run(&mut self) -> Result<Vec<Token>, LexError> {
        let mut out = Vec::new();
        loop {
            while matches!(self.peek(), Some(' ') | Some('\t') | Some('\r')) {
                self.advance();
            }
            let Some(c) = self.peek() else { break };
            let line = self.line;
            let col = self.col;
            let glued = self.pos == self.last_end;
            match c {
                '\n' => {
                    self.advance();
                    out.push(Token {
                        kind: TokenKind::Newline,
                        line,
                        col,
                        glued: false,
                    });
                    self.last_end = usize::MAX;
                }
                '!' if self.peek_at(1) == Some('#') => {
                    self.advance();
                    self.advance();
                    while let Some(ch) = self.peek() {
                        if ch == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                '<' if self.peek_at(1) == Some('#') => {
                    self.advance();
                    self.advance();
                    loop {
                        match self.peek() {
                            None => {
                                return Err(LexError {
                                    msg: "unterminated multiline comment (missing '#>')".into(),
                                    line,
                                    col,
                                    incomplete: true,
                                });
                            }
                            Some('#') if self.peek_at(1) == Some('>') => {
                                self.advance();
                                self.advance();
                                break;
                            }
                            _ => {
                                self.advance();
                            }
                        }
                    }
                }
                '"' | '\'' | '`' => {
                    let kind = self.lex_string(c, line)?;
                    out.push(Token {
                        kind,
                        line,
                        col,
                        glued,
                    });
                    self.last_end = self.pos;
                }
                '0'..='9' => {
                    let kind = self.lex_number(line)?;
                    out.push(Token {
                        kind,
                        line,
                        col,
                        glued,
                    });
                    self.last_end = self.pos;
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let mut s = String::new();
                    while let Some(ch) = self.peek() {
                        if ch.is_ascii_alphanumeric() || ch == '_' {
                            s.push(ch);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    out.push(Token {
                        kind: keyword_or_ident(s),
                        line,
                        col,
                        glued,
                    });
                    self.last_end = self.pos;
                }
                _ => {
                    let kind = self.lex_operator()?;
                    out.push(Token {
                        kind,
                        line,
                        col,
                        glued,
                    });
                    self.last_end = self.pos;
                }
            }
        }
        out.push(Token {
            kind: TokenKind::Eof,
            line: self.line,
            col: self.col,
            glued: false,
        });
        Ok(out)
    }
}

fn keyword_or_ident(s: String) -> TokenKind {
    match s.as_str() {
        "import" => TokenKind::Import,
        "as" => TokenKind::As,
        "if" => TokenKind::If,
        "elif" => TokenKind::Elif,
        "else" => TokenKind::Else,
        "for" => TokenKind::For,
        "in" => TokenKind::In,
        "while" => TokenKind::While,
        "unless" => TokenKind::Unless,
        "try" => TokenKind::Try,
        "catch" => TokenKind::Catch,
        "finally" => TokenKind::Finally,
        "fn" => TokenKind::Fn,
        "class" => TokenKind::Class,
        "return" => TokenKind::Return,
        "break" => TokenKind::Break,
        "continue" => TokenKind::Continue,
        "true" => TokenKind::True,
        "false" => TokenKind::False,
        "null" => TokenKind::Null,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "not" => TokenKind::Not,
        "match" => TokenKind::Match,
        _ => TokenKind::Ident(s),
    }
}

pub fn lex(src: &str, start_line: usize) -> Result<Vec<Token>, LexError> {
    let mut lx = Lexer {
        chars: src.chars().collect(),
        pos: 0,
        line: start_line,
        col: 1,
        last_end: usize::MAX,
    };
    lx.run()
}
