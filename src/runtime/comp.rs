use super::{ExecResult, Runtime};
use crate::ast::*;
use crate::builtin;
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

    fn comp_range_spec(
        &mut self,
        iter: &Expr,
        env: &Env,
    ) -> ExecResult<Option<(i128, i128, i128)>> {
        let ExprKind::Call {
            callee,
            args,
            simple: true,
            ..
        } = &iter.kind
        else {
            return Ok(None);
        };
        let ExprKind::Ident {
            name: callee_name,
            slot: NO_PARAM_SLOT,
        } = &callee.kind
        else {
            return Ok(None);
        };
        let Some(callee_val) = env.get(*callee_name) else {
            return Ok(None);
        };
        if !builtin::is_range_builtin(&callee_val) {
            return Ok(None);
        }
        let mut arg_vals = Vec::with_capacity(args.len());
        for a in args {
            arg_vals.push(self.eval_expr(a, env)?);
        }
        self.call_lines.push(iter.line);
        let spec = builtin::range_spec(self, &arg_vals);
        self.call_lines.pop();
        Ok(Some(spec?))
    }

    pub(super) fn eval_list_comp(
        &mut self,
        targets: &[Target],
        iter: &Expr,
        body: &Expr,
        env: &Env,
        line: usize,
    ) -> ExecResult<Value> {
        let scope = env.child();
        let mut out = Vec::new();

        if targets.len() == 1 {
            if let Target::Name { name, ty: None } = &targets[0] {
                if let Some(spec) = self.comp_range_spec(iter, env)? {
                    let (start, step, count) = spec;
                    let mut value = start;
                    let mut remaining = count;
                    while remaining > 0 {
                        scope.define_untyped(*name, Value::Int(value as i64));
                        self.push_comp_item(body, &scope, &mut out)?;
                        value += step;
                        remaining -= 1;
                    }
                    return Ok(Value::array(out));
                }
            }
        }

        let iterable = self.eval_expr(iter, env)?;
        let items = self.iter_values(&iterable, line)?;
        for item in items {
            self.assign_unpacked(targets, item, &scope, line)?;
            self.push_comp_item(body, &scope, &mut out)?;
        }
        Ok(Value::array(out))
    }
}
