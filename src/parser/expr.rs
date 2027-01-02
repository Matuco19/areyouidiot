use super::describe::describe;
use super::{parse_embedded_expr, ParseError, Parser};
use crate::ast::*;
use crate::format::FormatSpec;
use crate::lexer::{StrSeg, TokenKind};
use crate::sym::Sym;
use std::collections::HashMap;
use std::rc::Rc;

pub(super) type ParsedArgs = (Vec<Expr>, Vec<(Sym, Expr)>, bool);

impl Parser {
    pub(super) fn bin(&self, op: BinOp, lhs: Expr, rhs: Expr, line: usize) -> Expr {
        Expr {
            kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)),
            line,
        }
    }

    pub(super) fn parse_not(&mut self) -> Result<Expr, ParseError> {
        self.skip_group_nl();
        if matches!(self.peek_kind(), TokenKind::Not) {
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let operand = self.parse_not()?;
            return Ok(Expr {
                kind: ExprKind::Unary(UnOp::Not, Box::new(operand)),
                line,
            });
        }
        self.parse_comparison()
    }

    pub(super) fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_not()?;
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::And | TokenKind::AmpAmp) {
                let line = self.line();
                self.bump();
                self.skip_newlines();
                let rhs = self.parse_not()?;
                lhs = Expr {
                    kind: ExprKind::Logical(LogOp::And, Box::new(lhs), Box::new(rhs)),
                    line,
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    pub(super) fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_and()?;
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::Or | TokenKind::PipePipe) {
                let line = self.line();
                self.bump();
                self.skip_newlines();
                let rhs = self.parse_and()?;
                lhs = Expr {
                    kind: ExprKind::Logical(LogOp::Or, Box::new(lhs), Box::new(rhs)),
                    line,
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    pub(super) fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_or()
    }

    pub(super) fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        self.skip_group_nl();
        let line = self.line();
        let op = match self.peek_kind() {
            TokenKind::Minus => Some(UnOp::Neg),
            TokenKind::Plus => Some(UnOp::Pos),
            TokenKind::Bang => Some(UnOp::Not),
            TokenKind::Tilde => Some(UnOp::BitNot),
            _ => None,
        };
        if let Some(op) = op {
            self.bump();
            self.skip_newlines();
            let operand = self.parse_unary()?;
            return Ok(Expr {
                kind: ExprKind::Unary(op, Box::new(operand)),
                line,
            });
        }
        self.parse_power()
    }

    pub(super) fn parse_factor(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_unary()?;
        loop {
            self.skip_group_nl();
            let op = match self.peek_kind() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::SlashSlash => BinOp::FloorDiv,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let rhs = self.parse_unary()?;
            lhs = self.bin(op, lhs, rhs, line);
        }
        Ok(lhs)
    }

    pub(super) fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_factor()?;
        loop {
            self.skip_group_nl();
            let op = match self.peek_kind() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let rhs = self.parse_factor()?;
            lhs = self.bin(op, lhs, rhs, line);
        }
        Ok(lhs)
    }

    pub(super) fn parse_shift(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_term()?;
        loop {
            self.skip_group_nl();
            let op = match self.peek_kind() {
                TokenKind::LtLt => BinOp::Shl,
                TokenKind::GtGt => BinOp::Shr,
                _ => break,
            };
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let rhs = self.parse_term()?;
            lhs = self.bin(op, lhs, rhs, line);
        }
        Ok(lhs)
    }

    pub(super) fn parse_bitand(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_shift()?;
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::Amp) {
                let line = self.line();
                self.bump();
                self.skip_newlines();
                let rhs = self.parse_shift()?;
                lhs = self.bin(BinOp::BitAnd, lhs, rhs, line);
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    pub(super) fn parse_bitxor(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_bitand()?;
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::Caret) {
                let line = self.line();
                self.bump();
                self.skip_newlines();
                let rhs = self.parse_bitand()?;
                lhs = self.bin(BinOp::BitXor, lhs, rhs, line);
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    pub(super) fn parse_bitor(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_bitxor()?;
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::Pipe) {
                let line = self.line();
                self.bump();
                self.skip_newlines();
                let rhs = self.parse_bitxor()?;
                lhs = self.bin(BinOp::BitOr, lhs, rhs, line);
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    pub(super) fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_bitor()?;
        loop {
            self.skip_group_nl();
            let (op, consume) = match self.peek_kind() {
                TokenKind::EqEq => (Some(CmpOp::Eq), 1),
                TokenKind::BangEq => (Some(CmpOp::Ne), 1),
                TokenKind::Lt => (Some(CmpOp::Lt), 1),
                TokenKind::Le => (Some(CmpOp::Le), 1),
                TokenKind::Gt => (Some(CmpOp::Gt), 1),
                TokenKind::Ge => (Some(CmpOp::Ge), 1),
                TokenKind::In => (Some(CmpOp::In), 1),
                TokenKind::Not if matches!(self.peek_kind_at(1), TokenKind::In) => {
                    (Some(CmpOp::NotIn), 2)
                }
                _ => (None, 0),
            };
            let Some(op) = op else { break };
            let line = self.line();
            for _ in 0..consume {
                self.bump();
            }
            self.skip_newlines();
            let rhs = self.parse_bitor()?;
            lhs = Expr {
                kind: ExprKind::Compare(op, Box::new(lhs), Box::new(rhs)),
                line,
            };
        }
        Ok(lhs)
    }

    pub(super) fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        self.skip_group_nl();
        let line = self.line();
        match self.peek_kind() {
            TokenKind::Int(v) => {
                let v = *v;
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Int(v)),
                    line,
                })
            }
            TokenKind::Float(v) => {
                let v = *v;
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Float(v)),
                    line,
                })
            }
            TokenKind::Big(v) => {
                let v = v.clone();
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Big(Rc::new(v))),
                    line,
                })
            }
            TokenKind::True => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Bool(true)),
                    line,
                })
            }
            TokenKind::False => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Bool(false)),
                    line,
                })
            }
            TokenKind::Null => {
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Literal(Literal::Null),
                    line,
                })
            }
            TokenKind::Str(segs) => {
                let segs = segs.clone();
                self.bump();
                let mut parts = Vec::new();
                for seg in segs {
                    match seg {
                        StrSeg::Lit(s) => {
                            if !s.is_empty() {
                                parts.push(StrPart::Lit(Rc::from(s.as_str())));
                            }
                        }
                        StrSeg::Expr { src, spec } => {
                            let e = parse_embedded_expr(&src, line).map_err(|mut e| {
                                e.msg = format!("in string interpolation: {}", e.msg);
                                e.incomplete = false;
                                e
                            })?;
                            let spec = match spec {
                                Some(s) => Some(FormatSpec::parse(&s).map_err(|msg| {
                                    let mut e = self.err_at(
                                        line,
                                        format!(
                                            "in string interpolation: invalid format spec '{}': {}",
                                            s, msg
                                        ),
                                    );
                                    e.incomplete = false;
                                    e
                                })?),
                                None => None,
                            };
                            parts.push(StrPart::Expr {
                                expr: Box::new(e),
                                spec,
                            });
                        }
                    }
                }
                Ok(Expr {
                    kind: ExprKind::Str(parts),
                    line,
                })
            }
            TokenKind::Ident(name) => {
                let sym = Sym::new(name);
                self.bump();
                Ok(Expr {
                    kind: ExprKind::Ident {
                        name: sym,
                        slot: NO_PARAM_SLOT,
                    },
                    line,
                })
            }
            TokenKind::LParen => {
                self.bump();
                self.group_depth += 1;
                self.skip_newlines();
                let e = self.parse_expr()?;
                self.skip_newlines();
                self.expect(&TokenKind::RParen, "')' after grouped expression")?;
                self.group_depth -= 1;
                Ok(e)
            }
            TokenKind::LBracket => {
                self.bump();
                self.group_depth += 1;
                self.skip_newlines();
                if matches!(self.peek_kind(), TokenKind::For) {
                    return self.parse_list_comp(line);
                }
                let mut items = Vec::new();
                while !matches!(self.peek_kind(), TokenKind::RBracket) {
                    if self.at_end() {
                        return Err(self.err_here("expected ']' to close array literal"));
                    }
                    items.push(self.parse_expr()?);
                    self.skip_newlines();
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                    self.skip_newlines();
                }
                self.expect(&TokenKind::RBracket, "']' to close array literal")?;
                self.group_depth -= 1;
                Ok(Expr {
                    kind: ExprKind::Array(items),
                    line,
                })
            }
            TokenKind::LBrace => {
                self.bump();
                self.group_depth += 1;
                self.skip_newlines();
                let mut pairs = Vec::new();
                while !matches!(self.peek_kind(), TokenKind::RBrace) {
                    if self.at_end() {
                        return Err(self.err_here("expected '}' to close dictionary literal"));
                    }
                    let key = self.parse_expr()?;
                    self.skip_newlines();
                    self.expect(&TokenKind::Colon, "':' between dictionary key and value")?;
                    self.skip_newlines();
                    let value = self.parse_expr()?;
                    pairs.push((key, value));
                    self.skip_newlines();
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                    self.skip_newlines();
                }
                self.expect(&TokenKind::RBrace, "'}' to close dictionary literal")?;
                self.group_depth -= 1;
                Ok(Expr {
                    kind: ExprKind::Dict(pairs),
                    line,
                })
            }
            TokenKind::Fn => {
                self.bump();
                let params = self.parse_params()?;
                let (ret, body) = self.parse_fn_tail()?;
                Ok(Expr {
                    kind: ExprKind::Lambda(Rc::new(FunctionDef {
                        name: "<lambda>".to_string(),
                        params,
                        ret,
                        body,
                    })),
                    line,
                })
            }
            TokenKind::Match => self.parse_match(),
            TokenKind::If => self.parse_ternary(),
            other => Err(self.err_here(format!("expected expression, found {}", describe(other)))),
        }
    }

    pub(super) fn parse_args(&mut self) -> Result<ParsedArgs, ParseError> {
        self.expect(&TokenKind::LParen, "'(' before arguments")?;
        self.group_depth += 1;
        self.skip_newlines();
        let mut args = Vec::new();
        let mut kwargs: Vec<(Sym, Expr)> = Vec::new();
        let mut seen_keyword = false;
        let mut has_placeholder = false;
        while !matches!(self.peek_kind(), TokenKind::RParen) {
            if self.at_end() {
                return Err(self.err_here("expected ')' to close argument list"));
            }
            let is_keyword = matches!(self.peek_kind(), TokenKind::Ident(_))
                && matches!(self.peek_kind_at(1), TokenKind::Eq);
            if is_keyword {
                let line = self.line();
                let name = match self.peek_kind() {
                    TokenKind::Ident(s) => s.clone(),
                    _ => unreachable!(),
                };
                self.bump();
                self.bump();
                self.skip_newlines();
                if kwargs.iter().any(|(n, _)| n.as_str() == name) {
                    return Err(self.err_at(
                        line,
                        format!("keyword argument '{}' specified multiple times", name),
                    ));
                }
                let value = match self.try_parse_placeholder() {
                    Some(e) => {
                        has_placeholder = true;
                        e
                    }
                    None => self.parse_expr()?,
                };
                kwargs.push((Sym::new(&name), value));
                seen_keyword = true;
            } else {
                if seen_keyword {
                    return Err(self.err_here("positional argument cannot follow keyword argument"));
                }
                let value = match self.try_parse_placeholder() {
                    Some(e) => {
                        has_placeholder = true;
                        e
                    }
                    None => self.parse_expr()?,
                };
                args.push(value);
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::RParen, "')' to close argument list")?;
        self.group_depth -= 1;
        let simple = kwargs.is_empty() && !has_placeholder;
        Ok((args, kwargs, simple))
    }

    fn try_parse_placeholder(&mut self) -> Option<Expr> {
        if matches!(self.peek_kind(), TokenKind::Ident(s) if s == "_")
            && matches!(self.peek_kind_at(1), TokenKind::Comma | TokenKind::RParen)
        {
            let line = self.line();
            self.bump();
            Some(Expr {
                kind: ExprKind::Placeholder,
                line,
            })
        } else {
            None
        }
    }

    pub(super) fn parse_postfix(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_primary()?;
        loop {
            self.skip_group_nl();
            match self.peek_kind() {
                TokenKind::LParen => {
                    let line = self.line();
                    let (args, kwargs, simple) = self.parse_args()?;
                    expr = Expr {
                        kind: ExprKind::Call {
                            callee: Box::new(expr),
                            args,
                            kwargs,
                            simple,
                        },
                        line,
                    };
                }
                TokenKind::LBracket if self.peek_token().glued => {
                    let line = self.line();
                    self.bump();
                    self.group_depth += 1;
                    self.skip_newlines();
                    if matches!(self.peek_kind(), TokenKind::RBracket) {
                        return Err(self.err_at(line, "empty index expression"));
                    }
                    let first = if matches!(self.peek_kind(), TokenKind::Colon) {
                        None
                    } else {
                        Some(self.parse_expr()?)
                    };
                    self.skip_newlines();
                    if self.eat(&TokenKind::Colon) {
                        self.skip_newlines();
                        let stop =
                            if matches!(self.peek_kind(), TokenKind::Colon | TokenKind::RBracket) {
                                None
                            } else {
                                Some(self.parse_expr()?)
                            };
                        self.skip_newlines();
                        let step = if self.eat(&TokenKind::Colon) {
                            self.skip_newlines();
                            if matches!(self.peek_kind(), TokenKind::RBracket) {
                                None
                            } else {
                                Some(self.parse_expr()?)
                            }
                        } else {
                            None
                        };
                        self.skip_newlines();
                        self.expect(&TokenKind::RBracket, "']' after slice")?;
                        self.group_depth -= 1;
                        expr = Expr {
                            kind: ExprKind::Slice {
                                object: Box::new(expr),
                                start: first.map(Box::new),
                                stop: stop.map(Box::new),
                                step: step.map(Box::new),
                            },
                            line,
                        };
                    } else {
                        let idx =
                            first.ok_or_else(|| self.err_at(line, "expected index expression"))?;
                        self.skip_newlines();
                        self.expect(&TokenKind::RBracket, "']' after index")?;
                        self.group_depth -= 1;
                        expr = Expr {
                            kind: ExprKind::Index {
                                object: Box::new(expr),
                                index: Box::new(idx),
                            },
                            line,
                        };
                    }
                }
                TokenKind::Dot => {
                    let line = self.line();
                    self.bump();
                    let name = self.property_name()?;
                    expr = Expr {
                        kind: ExprKind::Attr {
                            object: Box::new(expr),
                            name,
                        },
                        line,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    pub(super) fn parse_power(&mut self) -> Result<Expr, ParseError> {
        let base = self.parse_postfix()?;
        self.skip_group_nl();
        if matches!(self.peek_kind(), TokenKind::StarStar) {
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let exp = self.parse_unary()?;
            return Ok(self.bin(BinOp::Pow, base, exp, line));
        }
        Ok(base)
    }

    pub(super) fn parse_pattern(&mut self) -> Result<Pattern, ParseError> {
        let first = self.parse_pattern_atom()?;
        self.skip_group_nl();
        if !matches!(self.peek_kind(), TokenKind::PipePipe | TokenKind::Or) {
            return Ok(first);
        }
        let mut patterns = vec![first];
        loop {
            self.skip_group_nl();
            if matches!(self.peek_kind(), TokenKind::PipePipe | TokenKind::Or) {
                self.bump();
                self.skip_newlines();
                patterns.push(self.parse_pattern_atom()?);
            } else {
                break;
            }
        }
        Ok(Pattern::Or(patterns))
    }

    fn parse_pattern_atom(&mut self) -> Result<Pattern, ParseError> {
        self.skip_group_nl();
        match self.peek_kind() {
            TokenKind::Ident(s) if s == "_" => {
                self.bump();
                Ok(Pattern::Wildcard)
            }
            TokenKind::Ident(_) | TokenKind::Fn => {
                let ty = self.parse_type()?;
                Ok(Pattern::Type(ty))
            }
            TokenKind::Int(v) => {
                let v = *v;
                self.bump();
                Ok(Pattern::Literal(Literal::Int(v)))
            }
            TokenKind::Float(v) => {
                let v = *v;
                self.bump();
                Ok(Pattern::Literal(Literal::Float(v)))
            }
            TokenKind::Big(v) => {
                let v = v.clone();
                self.bump();
                Ok(Pattern::Literal(Literal::Big(Rc::new(v))))
            }
            TokenKind::True => {
                self.bump();
                Ok(Pattern::Literal(Literal::Bool(true)))
            }
            TokenKind::False => {
                self.bump();
                Ok(Pattern::Literal(Literal::Bool(false)))
            }
            TokenKind::Null => {
                self.bump();
                Ok(Pattern::Literal(Literal::Null))
            }
            TokenKind::Str(segs) => {
                let segs = segs.clone();
                let line = self.line();
                self.bump();
                let mut out = String::new();
                for seg in segs {
                    match seg {
                        StrSeg::Lit(s) => out.push_str(&s),
                        StrSeg::Expr { .. } => {
                            return Err(self.err_at(
                                line,
                                "string interpolation is not allowed in a match pattern",
                            ));
                        }
                    }
                }
                Ok(Pattern::Str(Rc::from(out.as_str())))
            }
            TokenKind::Minus => {
                let line = self.line();
                self.bump();
                match self.peek_kind() {
                    TokenKind::Int(v) => {
                        let v = *v;
                        self.bump();
                        Ok(Pattern::Literal(Literal::Int(-v)))
                    }
                    TokenKind::Float(v) => {
                        let v = *v;
                        self.bump();
                        Ok(Pattern::Literal(Literal::Float(-v)))
                    }
                    TokenKind::Big(v) => {
                        let v = v.clone();
                        self.bump();
                        Ok(Pattern::Literal(Literal::Big(Rc::new(v.negated()))))
                    }
                    _ => Err(self.err_at(line, "expected a number after '-' in a match pattern")),
                }
            }
            other => {
                Err(self.err_here(format!("expected match pattern, found {}", describe(other))))
            }
        }
    }

    pub(super) fn parse_match(&mut self) -> Result<Expr, ParseError> {
        let line = self.line();
        self.bump();
        self.expect(&TokenKind::LParen, "'(' after 'match'")?;
        self.group_depth += 1;
        self.skip_newlines();
        let subject = self.parse_expr()?;
        self.skip_newlines();
        self.expect(&TokenKind::RParen, "')' after match value")?;
        self.group_depth -= 1;
        self.skip_newlines();
        self.expect(&TokenKind::LBracket, "'[' to start match patterns")?;
        self.group_depth += 1;
        self.skip_newlines();
        if matches!(self.peek_kind(), TokenKind::RBracket) {
            return Err(self.err_here("match needs at least one pattern"));
        }
        let first = self.parse_pattern()?;
        self.skip_newlines();
        if !self.eat(&TokenKind::Eq) {
            self.expect(&TokenKind::RBracket, "']' after match pattern")?;
            self.group_depth -= 1;
            return Ok(Expr {
                kind: ExprKind::MatchTest {
                    subject: Box::new(subject),
                    pattern: first,
                },
                line,
            });
        }
        self.skip_newlines();
        let mut arms: Vec<MatchArm> = Vec::new();
        let first_body = self.parse_match_body()?;
        arms.push(MatchArm {
            pattern: first,
            body: first_body,
        });
        self.skip_newlines();
        while self.eat(&TokenKind::Comma) {
            self.skip_newlines();
            if matches!(self.peek_kind(), TokenKind::RBracket) {
                break;
            }
            let pat = self.parse_pattern()?;
            self.skip_newlines();
            self.expect(&TokenKind::Eq, "'=' after match pattern")?;
            let body = self.parse_match_body()?;
            arms.push(MatchArm { pattern: pat, body });
            self.skip_newlines();
        }
        self.expect(&TokenKind::RBracket, "']' to close match arms")?;
        self.group_depth -= 1;
        let int_dispatch = build_int_dispatch(&arms);
        Ok(Expr {
            kind: ExprKind::Match {
                subject: Box::new(subject),
                arms,
                int_dispatch,
            },
            line,
        })
    }

    fn parse_match_body(&mut self) -> Result<MatchArmBody, ParseError> {
        self.skip_newlines();
        if matches!(self.peek_kind(), TokenKind::LBracket) {
            let is_block = matches!(
                self.peek_kind_at(1),
                TokenKind::Newline
                    | TokenKind::Return
                    | TokenKind::Break
                    | TokenKind::Continue
                    | TokenKind::If
                    | TokenKind::Unless
                    | TokenKind::For
                    | TokenKind::While
                    | TokenKind::Try
                    | TokenKind::Import
                    | TokenKind::Class
            ) || (matches!(self.peek_kind_at(1), TokenKind::Fn)
                && matches!(self.peek_kind_at(2), TokenKind::Colon));
            if is_block {
                return Ok(MatchArmBody::Block(self.parse_block()?));
            }
        }
        Ok(MatchArmBody::Expr(self.parse_expr()?))
    }

    fn parse_bracketed_value(&mut self, what: &str) -> Result<Expr, ParseError> {
        self.expect(&TokenKind::LBracket, what)?;
        self.group_depth += 1;
        self.skip_newlines();
        let e = self.parse_expr()?;
        self.skip_newlines();
        self.expect(&TokenKind::RBracket, "']' to close expression")?;
        self.group_depth -= 1;
        Ok(e)
    }

    pub(super) fn parse_ternary(&mut self) -> Result<Expr, ParseError> {
        let line = self.line();
        self.bump();
        let cond = self.parse_cond_bracket()?;
        self.skip_newlines();
        let then_expr = self.parse_bracketed_value("'[' after ternary condition")?;
        self.skip_newlines();
        let save = self.pos;
        self.eat(&TokenKind::Comma);
        self.skip_newlines();
        let else_expr = if self.eat(&TokenKind::Else) {
            self.skip_newlines();
            Some(Box::new(self.parse_bracketed_value("'[' after 'else'")?))
        } else {
            self.pos = save;
            None
        };
        Ok(Expr {
            kind: ExprKind::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr,
            },
            line,
        })
    }

    fn parse_list_comp(&mut self, line: usize) -> Result<Expr, ParseError> {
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
        self.skip_newlines();
        let body = self.parse_bracketed_value("'[' to start comprehension body")?;
        self.skip_newlines();
        self.expect(&TokenKind::RBracket, "']' to close array literal")?;
        self.group_depth -= 1;
        Ok(Expr {
            kind: ExprKind::ListComp {
                targets,
                iter: Box::new(iter),
                body: Box::new(body),
            },
            line,
        })
    }
}

pub(super) fn expr_into_target(expr: Expr) -> Result<Target, ParseError> {
    let line = expr.line;
    match expr.kind {
        ExprKind::Ident { name, .. } => Ok(Target::Name { name, ty: None }),
        ExprKind::Index { object, index } => Ok(Target::Index {
            object: *object,
            index: *index,
        }),
        ExprKind::Attr { object, name } => Ok(Target::Attr {
            object: *object,
            name,
        }),
        _ => Err(ParseError {
            msg: "invalid assignment target".into(),
            line,
            col: 1,
            incomplete: false,
        }),
    }
}

fn build_int_dispatch(arms: &[MatchArm]) -> Option<HashMap<i64, usize>> {
    if arms.len() < 8 {
        return None;
    }
    let mut map = HashMap::with_capacity(arms.len());
    for (i, arm) in arms.iter().enumerate() {
        match &arm.pattern {
            Pattern::Literal(Literal::Int(v)) => {
                map.entry(*v).or_insert(i);
            }
            Pattern::Or(patterns)
                if !patterns.is_empty()
                    && patterns
                        .iter()
                        .all(|p| matches!(p, Pattern::Literal(Literal::Int(_)))) =>
            {
                for p in patterns {
                    if let Pattern::Literal(Literal::Int(v)) = p {
                        map.entry(*v).or_insert(i);
                    }
                }
            }
            _ => return None,
        }
    }
    Some(map)
}
