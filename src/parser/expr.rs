use crate::ast::*;
use super::{ParseError, Parser};

impl Parser {
    pub(super) fn bin(&self, op: BinOp, lhs: Expr, rhs: Expr, line: usize) -> Expr {
        Expr { kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line }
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