use super::expr::expr_into_target;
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
            _ => {
                return Err(self.err_here(format!(
                    "expected type name, found {}",
                    self.describe_here()
                )))
            }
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
        let mut variadic_seen = false;
        while !matches!(self.peek_kind(), TokenKind::RParen) {
            if self.at_end() {
                return Err(self.err_here("expected ')' to close parameter list"));
            }
            let variadic = self.eat(&TokenKind::DotDotDot);
            self.skip_newlines();
            let name = Sym::new(&self.expect_ident(if variadic {
                "parameter name after '...'"
            } else {
                "parameter name"
            })?);
            let ty = if self.eat(&TokenKind::Colon) {
                Some(self.parse_type()?)
            } else {
                None
            };
            let default = if variadic {
                if matches!(self.peek_kind(), TokenKind::Eq) {
                    return Err(self.err_here("variadic parameter cannot have a default value"));
                }
                None
            } else if self.eat(&TokenKind::Eq) {
                self.skip_newlines();
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param {
                name,
                ty,
                default,
                variadic,
            });
            if variadic {
                variadic_seen = true;
            }
            self.skip_newlines();
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            self.skip_newlines();
            if variadic_seen && !matches!(self.peek_kind(), TokenKind::RParen) {
                return Err(self.err_here("variadic parameter must be the last parameter"));
            }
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
                TokenKind::Newline if depth == 0 => {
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

        let mut alias = None;
        if self.eat(&TokenKind::As) {
            alias = Some(self.expect_ident("alias after 'as'")?);
        }
        Ok(Stmt {
            kind: StmtKind::Import { path, alias },
            line,
        })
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
        while matches!(self.peek_kind(), TokenKind::Newline | TokenKind::Comma) {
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
            TokenKind::Fn if matches!(self.peek_kind_at(1), TokenKind::Colon) => {
                self.parse_fn_decl(line)
            }
            TokenKind::Class => self.parse_class(line),
            TokenKind::If => self.parse_if_stmt(line),
            TokenKind::Unless => self.parse_unless_stmt(line),
            TokenKind::For => self.parse_for(line),
            TokenKind::While => self.parse_while(line),
            TokenKind::Try => self.parse_try(line),
            TokenKind::Return => {
                self.bump();
                let value = if matches!(
                    self.peek_kind(),
                    TokenKind::Newline | TokenKind::RBracket | TokenKind::Eof
                ) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(Stmt {
                    kind: StmtKind::Return(value, line),
                    line,
                })
            }
            TokenKind::Break => {
                self.bump();
                Ok(Stmt {
                    kind: StmtKind::Break(line),
                    line,
                })
            }
            TokenKind::Continue => {
                self.bump();
                Ok(Stmt {
                    kind: StmtKind::Continue(line),
                    line,
                })
            }
            TokenKind::Else | TokenKind::Elif | TokenKind::Catch | TokenKind::Finally => Err(self
                .err_here(format!(
                    "unexpected {} without a matching statement",
                    self.describe_here()
                ))),
            _ => self.parse_assign_or_expr(line),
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
                let already = self
                    .errors
                    .last()
                    .is_some_and(|l| l.incomplete && l.line == e.line);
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
                    if !matches!(self.peek_kind(), TokenKind::Newline) {
                        let e = self.err_here(format!(
                            "expected newline or ']', found {}",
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
        self.expect(
            &TokenKind::Colon,
            "':' after 'fn' in a function declaration",
        )?;
        let name = self.expect_ident("function name")?;
        let params = self.parse_params()?;
        let (ret, body) = self.parse_fn_tail()?;
        Ok(Stmt {
            kind: StmtKind::FnDecl(Rc::new(FunctionDef {
                name,
                params,
                ret,
                body,
            })),
            line,
        })
    }

    pub(super) fn parse_class(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        self.expect(&TokenKind::Colon, "':' after 'class'")?;
        let name = self.expect_ident("class name")?;
        let parent = if self.eat(&TokenKind::LParen) {
            self.group_depth += 1;
            self.skip_newlines();
            let e = if matches!(self.peek_kind(), TokenKind::RParen) {
                None
            } else {
                Some(self.parse_expr()?)
            };
            self.skip_newlines();
            self.expect(&TokenKind::RParen, "')' after parent class")?;
            self.group_depth -= 1;
            e
        } else {
            None
        };
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(Stmt {
            kind: StmtKind::ClassDecl { name, parent, body },
            line,
        })
    }

    pub(super) fn parse_if_stmt(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        let mut branches = Vec::new();
        loop {
            let cond = self.parse_cond_bracket()?;
            let body = self.parse_block()?;
            branches.push((cond, body));
            let save = self.pos;
            self.skip_clause_junk();
            match self.peek_kind() {
                TokenKind::Elif => {
                    self.bump();
                    continue;
                }
                TokenKind::Else => {
                    self.bump();
                    self.skip_newlines();
                    if self.eat(&TokenKind::If) {
                        continue;
                    }
                    let else_body = self.parse_block()?;
                    return Ok(Stmt {
                        kind: StmtKind::If {
                            branches,
                            else_body: Some(else_body),
                        },
                        line,
                    });
                }
                _ => {
                    self.pos = save;
                    break;
                }
            }
        }
        Ok(Stmt {
            kind: StmtKind::If {
                branches,
                else_body: None,
            },
            line,
        })
    }

    pub(super) fn parse_for(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        self.expect(&TokenKind::LBracket, "'[' after 'for'")?;
        self.group_depth += 1;
        self.skip_newlines();
        let mut targets = Vec::new();
        loop {
            let name = Sym::new(&self.expect_ident("loop variable name")?);
            let ty = if self.eat(&TokenKind::Colon) {
                Some(self.parse_type()?)
            } else {
                None
            };
            targets.push(Target::Name { name, ty });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::In, "'in' after loop variables")?;
        let iter = self.parse_expr()?;
        self.skip_newlines();
        self.expect(&TokenKind::RBracket, "']' to close for header")?;
        self.group_depth -= 1;
        let body = self.parse_block()?;
        Ok(Stmt {
            kind: StmtKind::For {
                targets,
                iter,
                body,
            },
            line,
        })
    }

    pub(super) fn parse_while(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        let cond = if matches!(self.peek_kind(), TokenKind::LBracket) {
            self.parse_cond_bracket()?
        } else {
            self.parse_expr()?
        };
        let body = self.parse_block()?;
        Ok(Stmt {
            kind: StmtKind::While { cond, body },
            line,
        })
    }

    pub(super) fn parse_try(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        let try_body = self.parse_block()?;
        let mut catch = None;
        let mut finally_body = None;

        let save = self.pos;
        self.skip_clause_junk();
        if matches!(self.peek_kind(), TokenKind::Catch) {
            self.bump();
            if !matches!(self.peek_kind(), TokenKind::LBracket) {
                return Err(self.err_here("expected '[' after 'catch'"));
            }
            self.bump();
            let name = self.expect_ident("catch variable name")?;
            self.expect(&TokenKind::RBracket, "']' after catch variable")?;
            self.skip_newlines();
            let body = self.parse_block()?;
            catch = Some((Some(name), body));
        } else {
            self.pos = save;
        }

        let save2 = self.pos;
        self.skip_clause_junk();
        if matches!(self.peek_kind(), TokenKind::Finally) {
            self.bump();
            self.skip_newlines();
            finally_body = Some(self.parse_block()?);
        } else {
            self.pos = save2;
        }

        if catch.is_none() && finally_body.is_none() {
            return Err(self.err_at(line, "'try' needs a 'catch' or 'finally' block"));
        }
        Ok(Stmt {
            kind: StmtKind::Try {
                body: try_body,
                catch,
                finally_body,
            },
            line,
        })
    }

    pub(super) fn parse_assign_or_expr(&mut self, line: usize) -> Result<Stmt, ParseError> {
        if matches!(self.peek_kind(), TokenKind::Ident(_)) {
            let save = self.pos;
            let mut targets: Vec<Target> = Vec::new();
            let mut ok = true;
            loop {
                let Some(name) = (match self.peek_kind() {
                    TokenKind::Ident(s) => Some(Sym::new(s)),
                    _ => None,
                }) else {
                    ok = false;
                    break;
                };
                self.bump();
                let ty = if self.eat(&TokenKind::Colon) {
                    Some(self.parse_type()?)
                } else {
                    None
                };
                targets.push(Target::Name { name, ty });
                if self.eat(&TokenKind::Comma) {
                    self.skip_newlines();
                    continue;
                }
                break;
            }
            if ok {
                if let Some(op) = self.parse_assign_op() {
                    let has_types = targets
                        .iter()
                        .any(|t| matches!(t, Target::Name { ty: Some(_), .. }));
                    if has_types && op != AssignOp::Set {
                        return Err(
                            self.err_here("typed declarations cannot use compound assignment")
                        );
                    }
                    if op != AssignOp::Set && targets.len() != 1 {
                        return Err(self.err_here("compound assignment needs exactly one target"));
                    }
                    self.bump();
                    let rhs = self.parse_rhs(op == AssignOp::Set)?;
                    if op != AssignOp::Set && matches!(rhs, Rhs::List(_)) {
                        return Err(self.err_at(line, "compound assignment takes a single value"));
                    }
                    return Ok(Stmt {
                        kind: StmtKind::Assign { targets, op, rhs },
                        line,
                    });
                }
            }
            self.pos = save;
        }

        let first = self.parse_expr()?;
        if let Some(op) = self.consume_assign_op() {
            let first_line = first.line;
            let target = expr_into_target(first)?;
            if op != AssignOp::Set && matches!(target, Target::Name { ty: Some(_), .. }) {
                return Err(self.err_at(line, "typed declarations cannot use compound assignment"));
            }
            let rhs = self.parse_rhs(false)?;
            Ok(Stmt {
                kind: StmtKind::Assign {
                    targets: vec![target],
                    op,
                    rhs,
                },
                line: first_line,
            })
        } else {
            Ok(Stmt {
                kind: StmtKind::Expr(first),
                line,
            })
        }
    }

    pub(super) fn parse_program_root(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        self.skip_seps();
        while !self.at_end() {
            let before = self.pos;
            let saved_depth = self.group_depth;
            match self.parse_stmt() {
                Ok(stmt) => {
                    stmts.push(stmt);
                    if self.at_end() {
                        break;
                    }
                    if !matches!(self.peek_kind(), TokenKind::Newline) {
                        let e = self.err_here(format!(
                            "expected newline between statements, found {}",
                            self.describe_here()
                        ));
                        self.errors.push(e);
                        self.sync_recover(false);
                    }
                    self.skip_seps();
                }
                Err(e) => {
                    self.errors.push(e);
                    self.group_depth = saved_depth;
                    if !self.at_end() && self.pos == before {
                        self.bump();
                    }
                    self.sync_recover(false);
                    self.skip_seps();
                }
            }
        }
        stmts
    }

    pub(super) fn parse_unless_stmt(&mut self, line: usize) -> Result<Stmt, ParseError> {
        self.bump();
        let cond = self.parse_cond_bracket()?;
        let body = self.parse_block()?;
        let save = self.pos;
        self.skip_clause_junk();
        if matches!(self.peek_kind(), TokenKind::Else) {
            self.bump();
            self.skip_newlines();
            let else_body = if matches!(self.peek_kind(), TokenKind::If) {
                let nested_line = self.line();
                vec![self.parse_if_stmt(nested_line)?]
            } else {
                self.parse_block()?
            };
            return Ok(Stmt {
                kind: StmtKind::Unless {
                    cond,
                    body,
                    else_body: Some(else_body),
                },
                line,
            });
        }
        self.pos = save;
        Ok(Stmt {
            kind: StmtKind::Unless {
                cond,
                body,
                else_body: None,
            },
            line,
        })
    }
}
