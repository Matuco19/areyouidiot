use crate::runtime::{ExecResult, Runtime};
use crate::sym::Sym;
use crate::value::*;
use std::rc::Rc;

pub(super) type NativeEntry = (&'static str, NativeImpl);

pub(super) const MAX_COLLECTION: usize = 100_000_000; // i will see another approach to dont insert hardcoded opinionated limit

pub(super) fn nf(name: &'static str, func: NativeImpl) -> Value {
    Value::NativeFn { name, func }
}

pub(super) fn set_functions(module: &Module, items: &[NativeEntry]) {
    for (name, func) in items {
        module.set(name, nf(name, *func));
    }
}

pub(super) fn define_functions(env: &Env, items: &[NativeEntry]) {
    for (name, func) in items {
        let _ = env.define(Sym::new(name), nf(name, *func), None);
    }
}

pub(super) fn want_int(rt: &Runtime, v: &Value, what: &str) -> ExecResult<i64> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Big(b) => b
            .to_i64()
            .ok_or_else(|| rt.fail(format!("{} is too large for an int", what))),
        other => Err(rt.fail(format!(
            "{} must be an integer, got '{}'",
            what,
            other.type_name()
        ))),
    }
}

pub(super) fn arity(
    rt: &Runtime,
    name: &str,
    args: &[Value],
    min: usize,
    max: usize,
) -> ExecResult<()> {
    if args.len() < min || args.len() > max {
        let expect = if min == max {
            format!("{}", min)
        } else {
            format!("{} to {}", min, max)
        };
        Err(rt.fail(format!(
            "{}() takes {} argument(s), got {}",
            name,
            expect,
            args.len()
        )))
    } else {
        Ok(())
    }
}

pub(super) fn exact(rt: &Runtime, name: &str, args: &[Value], n: usize) -> ExecResult<()> {
    if args.len() != n {
        Err(rt.fail(format!(
            "{}() takes exactly {} argument(s), got {}",
            name,
            n,
            args.len()
        )))
    } else {
        Ok(())
    }
}

pub(super) fn want_str(rt: &Runtime, v: &Value, what: &str) -> ExecResult<Rc<str>> {
    match v {
        Value::Str(s) => Ok(s.clone()),
        other => Err(rt.fail(format!(
            "{} must be a string, got '{}'",
            what,
            other.type_name()
        ))),
    }
}

pub(super) fn collect_iterable(rt: &Runtime, v: &Value) -> ExecResult<Vec<Value>> {
    match v {
        Value::Array(a) => Ok(a.borrow().clone()),
        Value::Str(s) => Ok(s.chars().map(|c| Value::str(c.to_string())).collect()),
        Value::Dict(d) => Ok(d.borrow().keys()),
        Value::Module(m) => Ok(m.names().into_iter().map(Value::str).collect()),
        other => Err(rt.fail(format!("'{}' object is not iterable", other.type_name()))),
    }
}

#[allow(clippy::manual_range_contains)]
pub(super) fn float_to_i64(f: f64) -> Option<i64> {
    if !f.is_finite() {
        return None;
    }
    let t = f.trunc();
    if t >= -9223372036854775808.0 && t < 9223372036854775808.0 {
        Some(t as i64)
    } else {
        None
    }
}

pub(super) fn want_float(rt: &Runtime, v: &Value, what: &str) -> ExecResult<f64> {
    match v {
        Value::Float(f) => Ok(*f),
        Value::Int(i) => Ok(*i as f64),
        Value::Big(b) => Ok(b.to_f64()),
        other => Err(rt.fail(format!(
            "{} must be a number, got '{}'",
            what,
            other.type_name()
        ))),
    }
}
