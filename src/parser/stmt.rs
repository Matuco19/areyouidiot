use super::{ParseError, Parser};
use crate::ast::*;
use crate::lexer::TokenKind;
use crate::sym::Sym;
use std::rc::Rc;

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

    pub(super) fn parse_import(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        self.expect(&TokenKind::Colon, "':' after 'import'")?;
        let mut path = vec![self.expect_ident("module name after 'import:'")?];
        while self.eat(&TokenKind::Dot) {
            path.push(self.expect_ident("module name after '.'")?);
        }

        let mut member = None;
        if matches!(self.peek_kind(), TokenKind::Semi) {
            let ident = match self.peek_kind_at(1) {
                TokenKind::Ident(name) => Some(name.clone()),
                _ => None,
            };
            if let Some(name) = ident {
                let after = self.peek_kind_at(2);
                if matches!(
                    after,
                    TokenKind::Newline | TokenKind::Semi | TokenKind::Eof | TokenKind::RBracket | TokenKind::As
                ) {
                    self.bump(); // ;
                    self.bump(); // member name
                    member = Some(name);
                }
            }
        }
        let mut alias = None;
        if self.eat(&TokenKind::As) {
            alias = Some(self.expect_ident("alias after 'as'")?);
        }
        Ok(Stmt { kind: StmtKind::Import { path, member, alias }, line })
    }
    
    pub(super) fn parse_cond_bracket(&mut self) -> Result<Expr, ParseError> {
        self.expect(&TokenKind::LBracket, "'[' before condition")?;
        self.group_depth += 1;
        self.skip_newlines();
        let cond = self.parse_expr()?;
        self.skip_newlines();
        self.expect(&TokenKind::RBracket, "']' after condition")?;
        self.group_depth -= 1;
        Ok(cond)
    }

    pub(super) fn skip_clause_junk(&mut self) {
        while matches!(
            self.peek_kind(),
            TokenKind::Newline | TokenKind::Semi | TokenKind::Comma
        ) {
            self.bump();
        }
    }

    pub(super) fn parse_assign_op(&self) -> Option<AssignOp> {
        match self.peek_kind() {
            TokenKind::Eq => Some(AssignOp::Set),
            TokenKind::PlusEq => Some(AssignOp::Add),
            TokenKind::MinusEq => Some(AssignOp::Sub),
            TokenKind::StarEq => Some(AssignOp::Mul),
            TokenKind::SlashEq => Some(AssignOp::Div),
            TokenKind::SlashSlashEq => Some(AssignOp::FloorDiv),
            TokenKind::PercentEq => Some(AssignOp::Mod),
            TokenKind::StarStarEq => Some(AssignOp::Pow),
            _ => None,
        }
    }

    pub(super) fn consume_assign_op(&mut self) -> Option<AssignOp> {
        let op = match self.peek_kind() {
            TokenKind::Eq => AssignOp::Set,
            TokenKind::PlusEq => AssignOp::Add,
            TokenKind::MinusEq => AssignOp::Sub,
            TokenKind::StarEq => AssignOp::Mul,
            TokenKind::SlashEq => AssignOp::Div,
            TokenKind::SlashSlashEq => AssignOp::FloorDiv,
            TokenKind::PercentEq => AssignOp::Mod,
            TokenKind::StarStarEq => AssignOp::Pow,
            _ => return None,
        };
        self.bump();
        Some(op)
    }

    pub(super) fn parse_rhs(&mut self, allow_list: bool) -> Result<Rhs, ParseError> {
        self.skip_newlines();
        let first = self.parse_expr()?;
        if allow_list && self.eat(&TokenKind::Comma) {
            let mut values = vec![first];
            self.skip_newlines();
            values.push(self.parse_expr()?);
            while self.eat(&TokenKind::Comma) {
                self.skip_newlines();
                values.push(self.parse_expr()?);
            }
            Ok(Rhs::List(values))
        } else {
            Ok(Rhs::Single(first))
        }
    }

    pub(super) fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        let line = self.line();
        match self.peek_kind() {
            TokenKind::Import => self.parse_import(line),
            TokenKind::Fn if matches!(self.peek_kind_at(1), TokenKind::Colon) => self.parse_fn_decl(line),
            TokenKind::Class => self.parse_class(line),
            TokenKind::If => todo!("parse if"),
            TokenKind::For => todo!("parse for"),
            TokenKind::While => todo!("parse while"),
            TokenKind::Try => todo!("parse try"),
            TokenKind::Throw => {
                self.bump();
                let e = self.parse_expr()?;
                Ok(Stmt { kind: StmtKind::Throw(e), line })
            }
            TokenKind::Return => {
                self.bump();
                let value = if matches!(
                    self.peek_kind(),
                    TokenKind::Newline | TokenKind::Semi | TokenKind::RBracket | TokenKind::Eof
                ) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(Stmt { kind: StmtKind::Return(value, line), line })
            }
            TokenKind::Break => {
                self.bump();
                Ok(Stmt { kind: StmtKind::Break(line), line })
            }
            TokenKind::Continue => {
                self.bump();
                Ok(Stmt { kind: StmtKind::Continue(line), line })
            }
            TokenKind::Else | TokenKind::Elif | TokenKind::Catch | TokenKind::Finally => {
                Err(self.err_here(format!("unexpected {} without a matching statement", self.describe_here())))
            }
            _ => todo!("parse expression"),
        }
    }

    pub(super) fn parse_block_inner(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.skip_seps();
        let mut stmts = Vec::new();
        loop {
            if matches!(self.peek_kind(), TokenKind::RBracket) {
                self.bump();
                return Ok(stmts);
            }
            if self.at_end() {
                let e = self.err_here("expected ']' to close block");
                let already = self.errors.last().map_or(false, |l| l.incomplete && l.line == e.line);
                if already {
                    return Ok(stmts);
                }
                return Err(e);
            }
            let before = self.pos;
            let saved_depth = self.group_depth;
            match self.parse_stmt() {
                Ok(stmt) => {
                    stmts.push(stmt);
                    if matches!(self.peek_kind(), TokenKind::RBracket) {
                        continue;
                    }
                    if self.at_end() {
                        continue;
                    }
                    if !matches!(self.peek_kind(), TokenKind::Newline | TokenKind::Semi) {
                        let e = self.err_here(format!(
                            "expected newline, ';' or ']', found {}",
                            self.describe_here()
                        ));
                        self.errors.push(e);
                        self.sync_recover(true);
                    }
                    self.skip_seps();
                }
                Err(e) => {
                    self.errors.push(e);
                    self.group_depth = saved_depth;
                    if !self.at_end() && self.pos == before {
                        self.bump();
                    }
                    self.sync_recover(true);
                    self.skip_seps();
                }
            }
        }
    }

    pub(super) fn parse_block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.expect(&TokenKind::LBracket, "'[' to start a block")?;
        let saved_depth = self.group_depth;
        self.group_depth = 0;
        let result = self.parse_block_inner();
        self.group_depth = saved_depth;
        result
    }

    pub(super) fn parse_fn_tail(&mut self) -> Result<(Vec<TypeAnn>, Vec<Stmt>), ParseError> {
        let save = self.pos;
        self.skip_newlines();
        if matches!(self.peek_kind(), TokenKind::LBracket) {
            if let Some(ret) = self.try_parse_ret_types() {
                self.skip_newlines();
                let body = self.parse_block()?;
                return Ok((ret, body));
            }
        }
        self.pos = save;
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok((Vec::new(), body))
    }

    pub(super) fn parse_fn_decl(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        self.expect(&TokenKind::Colon, "':' after 'fn' in a function declaration")?;
        let name = self.expect_ident("function name")?;
        let params = self.parse_params()?;
        let (ret, body) = self.parse_fn_tail()?;
        Ok(Stmt {
            kind: StmtKind::FnDecl(Rc::new(FunctionDef { name, params, ret, body })),
            line,
        })
    }

    pub(super) fn parse_class(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        let name = self.expect_ident("class name")?;
        let parent = if self.eat(&TokenKind::LParen) {
            self.group_depth += 1;
            self.skip_newlines();
            let e = self.parse_expr()?;
            self.skip_newlines();
            self.expect(&TokenKind::RParen, "')' after parent class")?;
            self.group_depth -= 1;
            Some(e)
        } else {
            None
        };
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(Stmt { kind: StmtKind::ClassDecl { name, parent, body }, line })
    }

}