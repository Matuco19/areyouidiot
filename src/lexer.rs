/// still wip
use crate::bigint::BigInt;

#[derive(Clone, Debug, PartialEq)]
pub enum StrSeg {
    Lit(String),
    Expr(String),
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
    Semi,
    Dot,
    Arrow,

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
    Try,
    Catch,
    Finally,
    Throw,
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

struct Lexer<'a> {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    last_end: usize,
    _src: &'a str,
}

/// extremely wip
impl<'a> Lexer<'a> {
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
        LexError { msg: msg.into(), line: self.line, col: self.col, incomplete: false }
    }

    fn lex_operator(&mut self) -> Result<TokenKind, LexError> {
        let c = self.advance().unwrap();
        let next = self.peek();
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
            ';' => TokenKind::Semi,
            '.' => TokenKind::Dot,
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
                if two(self, '>') {
                    TokenKind::Arrow
                } else if two(self, '=') {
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
            _ => {
                let _ = next;
                return Err(self.err(format!("unexpected character '{}'", c)));
            }
        };
        Ok(kind)
    }

    fn push_escaped(&mut self, out: &mut String, line: usize) -> Result<(), LexError> {
        let Some(esc) = self.advance() else {
            return Err(LexError { msg: "unterminated escape sequence".into(), line, col: self.col, incomplete: true });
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
                        return Err(LexError { msg: "unterminated \\x escape".into(), line, col: self.col, incomplete: true });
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
                            return Err(LexError { msg: "unterminated \\u{...} escape".into(), line, col: self.col, incomplete: true });
                        };
                        if ch == '}' {
                            break;
                        }
                        hex.push(ch);
                    }
                    let v = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or_else(|| {
                        LexError { msg: "invalid unicode escape".into(), line, col: self.col, incomplete: false }
                    })?;
                    out.push(v);
                } else {
                    let read4 = |this: &mut Self| -> Result<u32, LexError> {
                        let mut v = 0u32;
                        for _ in 0..4 {
                            let Some(ch) = this.advance() else {
                                return Err(LexError { msg: "unterminated \\u escape".into(), line, col: this.col, incomplete: true });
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
                                return Err(LexError { msg: "invalid unicode surrogate pair".into(), line, col: self.col, incomplete: false });
                            }
                        } else {
                            return Err(LexError { msg: "unpaired unicode surrogate".into(), line, col: self.col, incomplete: false });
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

    fn scan_interpolation(&mut self, string_line: usize) -> Result<String, LexError> {
        let mut src = String::new();
        let mut depth = 1usize;
        let mut in_quote: Option<char> = None;
        loop {
            let Some(c) = self.advance() else {
                return Err(LexError {
                    msg: "unterminated ${...} interpolation in string".into(),
                    line: string_line,
                    col: self.col,
                    incomplete: true,
                });
            };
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
                '{' => {
                    depth += 1;
                    src.push(c);
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(src);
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
                return Err(LexError { msg: "unterminated string literal".into(), line: start_line, col: self.col, incomplete: true });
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
                let expr = self.scan_interpolation(start_line)?;
                segs.push(StrSeg::Expr(expr));
            } else {
                lit.push(c);
            }
        }
    }

    fn lex_number() {
        todo!("todo lex_number");
    }

    fn run() {
        todo!("todo run");
    }

}