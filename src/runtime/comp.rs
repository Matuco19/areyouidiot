use super::{ExecResult, Runtime};
use crate::ast::*;
use crate::value::*;

impl Runtime {
    fn push_comp_item(&mut self, body: &Expr, env: &Env, out: &mut Vec<Value>) -> ExecResult<()> {
        if let ExprKind::Ternary {
            cond,
            then_expr,
            else_expr: None,
        } = &body.kind
        {
            if self.eval_expr(cond, env)?.truthy() {
                out.push(self.eval_expr(then_expr, env)?);
            }
            return Ok(());
        }
        out.push(self.eval_expr(body, env)?);
        Ok(())
    }
}
