//! parser still wip
use crate::lexer::{Token, TokenKind};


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

}
