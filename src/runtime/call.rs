use super::{ExecResult, Runtime, Signal};
use crate::ast::*;
use crate::fastvm::FastCode;
use crate::value::*;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

impl Runtime {
    pub(super) fn check_return_value(&self, def: &FunctionDef, value: Value, line: usize) -> ExecResult<Value> {
        if def.ret.is_empty() {
            return Ok(value);
        }
        if def.ret.len() == 1 {
            if matches!((&def.ret[0], &value), (TypeAnn::I64, Value::Int(_))) {
                return Ok(value);
            }
            return coerce_value(value, &def.ret[0])
                .map_err(|e| self.fail_at(line, format!("return value of '{}': {}", def.name, e)));
        }
        for ty in &def.ret {
            if value_matches_type(&value, ty) {
                return Ok(value);
            }
        }
        for ty in &def.ret {
            if let Ok(v) = coerce_value(value.clone(), ty) {
                return Ok(v);
            }
        }
        let names: Vec<&str> = def.ret.iter().map(|t| t.name()).collect();
        Err(self.fail_at(
            line,
            format!(
                "return value of '{}': expected one of [{}], got '{}'",
                def.name,
                names.join(", "),
                value.type_name()
            ),
        ))
    }

    #[inline]
    pub(super) fn take_scope(&mut self, parent: &Env) -> Env {
        match self.scope_pool.pop() {
            Some(env) => {
                env.reset_as_child(parent);
                env
            }
            None => parent.child(),
        }
    }

    pub(super) fn call_fast_function(
        &mut self,
        f: &Rc<Function>,
        fast: &Rc<FastCode>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: &[Value],
        line: usize,
    ) -> ExecResult<Value> {
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(line, format!("maximum recursion depth ({}) exceeded", self.max_call_depth)));
        }
        let def = &f.def;
        let offset = usize::from(bound_self.is_some());
        let total = args.len() + offset;
        if total > def.params.len() {
            return Err(self.fail_at(
                line,
                format!(
                    "function '{}' takes at most {} argument(s), got {}",
                    def.name,
                    def.params.len(),
                    total
                ),
            ));
        }
        let mut locals: [Value; 4] = [Value::Null, Value::Null, Value::Null, Value::Null];
        let count = def.params.len();
        if fast.simple_params && bound_self.is_none() && args.len() == count {
            for (i, arg) in args.iter().enumerate() {
                locals[i] = arg.clone();
            }
        } else {
            for (i, param) in def.params.iter().enumerate() {
                let mut value = if i == 0 && offset == 1 {
                    Value::Instance(bound_self.as_ref().unwrap().clone())
                } else if i >= offset && i - offset < args.len() {
                    args[i - offset].clone()
                } else if let Some(default) = &param.default {
                    self.eval_expr(default, &f.closure)?
                } else {
                    return Err(self.fail_at(
                        line,
                        format!("function '{}' missing argument '{}'", def.name, param.name),
                    ));
                };
                if let Some(ty) = &param.ty {
                    let already_ok = matches!((ty, &value), (TypeAnn::I64, Value::Int(_)));
                    if !already_ok {
                        value = coerce_value(value, ty)
                            .map_err(|e| self.fail_at(line, format!("in call to '{}': {}", def.name, e)))?;
                    }
                }
                locals[i] = value;
            }
        }
        self.call_depth += 1;
        let body = self.exec_fast(f, fast, &mut locals[..count]);
        self.call_depth -= 1;
        match body {
            Ok(value) => self.check_return_value(def, value, line),
            Err(e) => Err(e),
        }
    }

    pub fn call_value(&mut self, callee: Value, args: Vec<Value>, line: usize) -> ExecResult<Value> {
        todo!("calling value...");
    }

    pub(super) fn dispatch_call(&mut self, callee: Value, args: &[Value], line: usize) -> ExecResult<Value> {
        todo!("dispatch call")
    }

    #[inline]
    pub(super) fn call_function(&mut self, f: &Rc<Function>, bound_self: Option<Rc<RefCell<Instance>>>, args: Vec<Value>, line: usize) -> ExecResult<Value> {
        todo!("call function")
    }

    #[inline]
    pub(super) fn compare_op(&self, op: CmpOp, lv: &Value, rv: &Value, line: usize) -> ExecResult<bool> {
        if let (Value::Int(a), Value::Int(b)) = (lv, rv) {
            match op {
                CmpOp::Eq => return Ok(a == b),
                CmpOp::Ne => return Ok(a != b),
                CmpOp::Lt => return Ok(a < b),
                CmpOp::Le => return Ok(a <= b),
                CmpOp::Gt => return Ok(a > b),
                CmpOp::Ge => return Ok(a >= b),
                _ => {}
            }
        }
        match op {
            CmpOp::Eq => Ok(values_equal(lv, rv)),
            CmpOp::Ne => Ok(!values_equal(lv, rv)),
            CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => {
                let ord = compare_values(lv, rv).map_err(|e| self.fail_at(line, e))?;
                Ok(match op {
                    CmpOp::Lt => ord == Ordering::Less,
                    CmpOp::Le => ord != Ordering::Greater,
                    CmpOp::Gt => ord == Ordering::Greater,
                    CmpOp::Ge => ord != Ordering::Less,
                    _ => unreachable!(),
                })
            }
            CmpOp::In => contains_value(rv, lv).map_err(|e| self.fail_at(line, e)),
            CmpOp::NotIn => contains_value(rv, lv)
                .map(|v| !v)
                .map_err(|e| self.fail_at(line, e)),
        }
    }
}