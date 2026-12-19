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
}