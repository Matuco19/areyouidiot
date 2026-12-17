//! parser still wip
use crate::lexer::{Token, TokenKind};
use self::describe::describe;

mod describe;
mod resolve;
mod expr;

#[derive(Clone, Debug)]
pub struct ParseError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
    pub incomplete: bool,
}
struct Parser {
    toks: Vec<Token>,
    pos: usize,
    group_depth: usize,
    errors: Vec<ParseError>,
}

impl Parser {
    fn peek_token(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek_token().kind
    }

    #[inline]
    fn bump(&mut self) {
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.bump();
        }
    }

    fn peek_kind_at(&self, off: usize) -> &TokenKind {
        let idx = (self.pos + off).min(self.toks.len() - 1);
        &self.toks[idx].kind
    }

    fn line(&self) -> usize {
        self.peek_token().line
    }

    fn at_end(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn describe_here(&self) -> String {
        describe(self.peek_kind())
    }

    fn err_here(&self, msg: impl Into<String>) -> ParseError {
        ParseError { msg: msg.into(), line: self.line(), col: self.peek_token().col, incomplete: self.at_end() }
    }

    fn expect(&mut self, kind: &TokenKind, what: &str) -> Result<(), ParseError> {
        if self.peek_kind() == kind {
            self.bump();
            Ok(())
        } else {
            Err(self.err_here(format!("expected {}, found {}", what, self.describe_here())))
        }
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.peek_kind() == kind {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<String, ParseError> {
        let ident = match self.peek_kind() {
            TokenKind::Ident(s) => Some(s.clone()),
            _ => None,
        };
        if let Some(s) = ident {
            self.bump();
            Ok(s)
        } else {
            Err(self.err_here(format!("expected {}, found {}", what, self.describe_here())))
        }
    }


    fn err_at(&self, line: usize, msg: impl Into<String>) -> ParseError {
        ParseError { msg: msg.into(), line, col: self.peek_token().col, incomplete: false }
    }

    fn skip_seps(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline | TokenKind::Semi) {
            self.bump();
        }
    }

    fn skip_group_nl(&mut self) {
        if self.group_depth > 0 {
            self.skip_newlines();
        }
    }
}

