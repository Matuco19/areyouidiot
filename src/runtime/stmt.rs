use super::{ExecResult, Runtime, Signal};
use crate::ast::*;
use crate::sym::Sym;
use crate::value::*;

impl Runtime {
    pub(super) fn exec_range_for(
        &mut self,
        var: Sym,
        start: i128,
        step: i128,
        count: i128,
        body: &[Stmt],
        env: &Env,
        line: usize,
    ) -> ExecResult<()> {
        self.loop_depth += 1;
        let mut result = Ok(());
        let mut value = start;
        let mut remaining = count;
        while remaining > 0 {
            if let Err(e) = env.assign(var, Value::Int(value as i64), None) {
                result = Err(self.fail_at(line, e));
                break;
            }
            match self.exec_stmts(body, env) {
                Ok(()) | Err(Signal::Continue) => {}
                Err(Signal::Break) => break,
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
            value += step;
            remaining -= 1;
        }
        self.loop_depth -= 1;
        result
    }

    pub(super) fn read_target(&mut self, target: &Target, env: &Env, line: usize) -> ExecResult<Value> {
        match target {
            Target::Name { name, .. } => env
                .get(*name)
                .ok_or_else(|| self.fail_at(line, format!("undefined variable '{}'", name.as_str()))),
            Target::Index { object, index } => {
                let obj = self.eval_expr(object, env)?;
                let idx = self.eval_expr(index, env)?;
                self.index_get(&obj, &idx, line)
            }
            Target::Attr { object, name } => {
                let obj = self.eval_expr(object, env)?;
                self.get_attr(&obj, name, line)
            }
        }
    }

    pub(super) fn write_target(&mut self, target: &Target, value: Value, env: &Env, line: usize) -> ExecResult<()> {
        match target {
            Target::Name { name, ty } => env.assign(*name, value, ty.as_ref()).map_err(|e| self.fail_at(line, e)),
            Target::Index { object, index } => {
                let obj = self.eval_expr(object, env)?;
                let idx = self.eval_expr(index, env)?;
                self.index_set(&obj, idx, value, line)
            }
            Target::Attr { object, name } => {
                let obj = self.eval_expr(object, env)?;
                self.set_attr(&obj, name, value, line)
            }
        }
    }

    pub(super) fn unpack_value(&self, value: Value, count: usize, line: usize) -> ExecResult<Vec<Value>> {
        match value {
            Value::Array(a) => {
                let items = a.borrow().clone();
                if items.len() != count {
                    return Err(self.fail_at(
                        line,
                        format!("cannot unpack array of length {} into {} value(s)", items.len(), count),
                    ));
                }
                Ok(items)
            }
            other => Err(self.fail_at(
                line,
                format!("cannot unpack '{}' into {} value(s)", other.type_name(), count),
            )),
        }
    }

    pub(super) fn eval_rhs_values(&mut self, rhs: &Rhs, env: &Env) -> ExecResult<Vec<Value>> {
        match rhs {
            Rhs::Single(e) => Ok(vec![self.eval_expr(e, env)?]),
            Rhs::List(es) => {
                let mut vals = Vec::with_capacity(es.len());
                for e in es {
                    vals.push(self.eval_expr(e, env)?);
                }
                Ok(vals)
            }
        }
    }

    pub(super) fn assign_unpacked(&mut self, targets: &[Target], item: Value, env: &Env, line: usize) -> ExecResult<()> {
        if targets.len() == 1 {
            return self.write_target(&targets[0], item, env, line);
        }
        let items = self.unpack_value(item, targets.len(), line)?;
        for (t, v) in targets.iter().zip(items.into_iter()) {
            self.write_target(t, v, env, line)?;
        }
        Ok(())
    }

    pub(super) fn exec_assign(&mut self, targets: &[Target], op: AssignOp, rhs: &Rhs, env: &Env, line: usize) -> ExecResult<()> {
        if op != AssignOp::Set {
            let bin = match op {
                AssignOp::Add => BinOp::Add,
                AssignOp::Sub => BinOp::Sub,
                AssignOp::Mul => BinOp::Mul,
                AssignOp::Div => BinOp::Div,
                AssignOp::FloorDiv => BinOp::FloorDiv,
                AssignOp::Mod => BinOp::Mod,
                AssignOp::Pow => BinOp::Pow,
                AssignOp::Set => unreachable!(),
            };
            let rhs_value = match rhs {
                Rhs::Single(e) => self.eval_expr(e, env)?,
                Rhs::List(es) => {
                    let mut last = Value::Null;
                    for e in es {
                        last = self.eval_expr(e, env)?;
                    }
                    last
                }
            };
            let target = &targets[0];
            if let Target::Name { name, ty: None } = target {
                if let Value::Int(rv) = &rhs_value {
                    if env.try_compound_int(*name, bin, *rv).is_some() {
                        return Ok(());
                    }
                }
            }
            if let Target::Name { name, ty } = target {
                let current = env
                    .get(*name)
                    .ok_or_else(|| self.fail_at(line, format!("undefined variable '{}'", name.as_str())))?;
                let new_value = self.apply_binop(bin, current, rhs_value, line)?;
                return env.assign(*name, new_value, ty.as_ref()).map_err(|e| self.fail_at(line, e));
            }
            let current = self.read_target(target, env, line)?;
            let new_value = self.apply_binop(bin, current, rhs_value, line)?;
            return self.write_target(target, new_value, env, line);
        }

        if targets.len() == 1 {
            if let Rhs::Single(e) = rhs {
                let value = self.eval_expr(e, env)?;
                return self.write_target(&targets[0], value, env, line);
            }
        }

        let values = self.eval_rhs_values(rhs, env)?;
        if targets.len() == 1 {
            let value = match rhs {
                Rhs::Single(_) => values.into_iter().next().unwrap_or(Value::Null),
                Rhs::List(_) => Value::array(values),
            };
            return self.write_target(&targets[0], value, env, line);
        }

        let items = match rhs {
            Rhs::List(_) => {
                if values.len() != targets.len() {
                    return Err(self.fail_at(
                        line,
                        format!("cannot unpack {} value(s) into {} variable(s)", values.len(), targets.len()),
                    ));
                }
                values
            }
            Rhs::Single(_) => {
                let v = values.into_iter().next().unwrap_or(Value::Null);
                self.unpack_value(v, targets.len(), line)?
            }
        };
        for (t, v) in targets.iter().zip(items.into_iter()) {
            self.write_target(t, v, env, line)?;
        }
        Ok(())
    }

    pub(super) fn exec_stmt(&mut self, stmt: &Stmt, env: &Env) -> ExecResult<()> {
        todo!("exec stmt");
    }
}