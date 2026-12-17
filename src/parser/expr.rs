use crate::ast::*;
use super::{ParseError, Parser};
use crate::lexer::{TokenKind};

impl Parser {
    pub(super) fn bin(&self, op: BinOp, lhs: Expr, rhs: Expr, line: usize) -> Expr {
        Expr { kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line }
    }

    pub(super) fn parse_not(&mut self) -> Result<Expr, ParseError> {
        self.skip_group_nl();
        if matches!(self.peek_kind(), TokenKind::Not) {
            let line = self.line();
            self.bump();
            self.skip_newlines();
            let operand = self.parse_not()?;
            return Ok(Expr { kind: ExprKind::Unary(UnOp::Not, Box::new(operand)), line });
        }
        todo!("comparison")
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
                lhs = Expr { kind: ExprKind::Logical(LogOp::And, Box::new(lhs), Box::new(rhs)), line };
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
                lhs = Expr { kind: ExprKind::Logical(LogOp::Or, Box::new(lhs), Box::new(rhs)), line };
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
            return Ok(Expr { kind: ExprKind::Unary(op, Box::new(operand)), line });
        }
        todo!("power")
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
}

pub(super) fn expr_into_target(expr: Expr) -> Result<Target, ParseError> {
    let line = expr.line;
    match expr.kind {
        ExprKind::Ident { name, .. } => Ok(Target::Name { name, ty: None }),
        ExprKind::Index { object, index } => Ok(Target::Index { object: *object, index: *index }),
        ExprKind::Attr { object, name } => Ok(Target::Attr { object: *object, name }),
        _ => Err(ParseError { msg: "invalid assignment target".into(), line, col: 1, incomplete: false }),
    }
}