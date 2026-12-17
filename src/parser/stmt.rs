use super::{ParseError, Parser};
use crate::ast::*;
use crate::lexer::TokenKind;
use crate::sym::Sym;

impl Parser {
    pub(super) fn parse_type(&mut self) -> Result<TypeAnn, ParseError> {
        let mut name = match self.peek_kind() {
            TokenKind::Ident(s) => {
                let s = s.clone();
                self.bump();
                s
            }
            TokenKind::Fn => {
                self.bump();
                "fn".to_string()
            }
            _ => return Err(self.err_here(format!("expected type name, found {}", self.describe_here()))),
        };
        while self.eat(&TokenKind::Dot) {
            name.push('.');
            name.push_str(&self.expect_ident("type name after '.'")?);
        }
        Ok(TypeAnn::parse(&name))
    }
    
    pub(super) fn parse_params(&mut self) -> Result<Vec<Param>, ParseError> {
        self.expect(&TokenKind::LParen, "'(' before parameters")?;
        self.group_depth += 1;
        self.skip_newlines();
        let mut params = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RParen) {
            if self.at_end() {
                return Err(self.err_here("expected ')' to close parameter list"));
            }
            let name = Sym::new(&self.expect_ident("parameter name")?);
            let ty = if self.eat(&TokenKind::Colon) {
                Some(self.parse_type()?)
            } else {
                None
            };
            let default = if self.eat(&TokenKind::Eq) {
                self.skip_newlines();
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param { name, ty, default });
            self.skip_newlines();
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            self.skip_newlines();
        }
        self.skip_newlines();
        self.expect(&TokenKind::RParen, "')' to close parameter list")?;
        self.group_depth -= 1;
        Ok(params)
    }

    pub(super) fn try_parse_ret_types(&mut self) -> Option<Vec<TypeAnn>> {
        let save = self.pos;
        let attempt = (|| -> Option<Vec<TypeAnn>> {
            if !self.eat(&TokenKind::LBracket) {
                return None;
            }
            self.skip_newlines();
            let mut types = Vec::new();
            while !matches!(self.peek_kind(), TokenKind::RBracket) {
                if self.at_end() {
                    return None;
                }
                types.push(self.parse_type().ok()?);
                self.skip_newlines();
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                self.skip_newlines();
            }
            if types.is_empty() || !self.eat(&TokenKind::RBracket) {
                return None;
            }
            self.skip_newlines();
            if !matches!(self.peek_kind(), TokenKind::LBracket) {
                return None;
            }
            Some(types)
        })();
        if attempt.is_none() {
            self.pos = save;
        }
        attempt
    }

    pub(super) fn sync_recover(&mut self, stop_at_block_end: bool) {
        let mut depth = 0usize;
        loop {
            match self.peek_kind() {
                TokenKind::Eof => return,
                TokenKind::LBracket | TokenKind::LParen | TokenKind::LBrace => {
                    depth += 1;
                    self.bump();
                }
                TokenKind::RBracket | TokenKind::RParen | TokenKind::RBrace => {
                    if depth > 0 {
                        depth -= 1;
                        self.bump();
                    } else if matches!(self.peek_kind(), TokenKind::RBracket) && stop_at_block_end {
                        return;
                    } else {
                        self.bump();
                    }
                }
                TokenKind::Newline | TokenKind::Semi if depth == 0 => {
                    self.bump();
                    return;
                }
                _ => {
                    self.bump();
                }
            }
        }
    }
    
}