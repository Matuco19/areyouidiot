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

}
