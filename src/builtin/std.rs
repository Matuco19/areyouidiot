use super::helpers::{
    arity, NativeEntry, want_int, MAX_COLLECTION,
};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::io::Write;

pub(super) const FUNCTIONS: &[NativeEntry] = &[
    ("print", builtin_print),
    ("range", builtin_range),
];

fn builtin_print(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    let mut line = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            line.push(' ');
        }
        line.push_str(&a.display());
    }
    line.push('\n');
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(line.as_bytes()).map_err(|e| rt.fail(format!("cannot write to stdout: {}", e)))?;
    Ok(Value::Null)
}

pub(crate) fn range_spec(rt: &Runtime, args: &[Value]) -> ExecResult<(i128, i128, i128)> {
    arity(rt, "range", args, 1, 3)?;
    let (start, stop, step) = match args.len() {
        1 => (0i64, want_int(rt, &args[0], "range stop")?, 1i64),
        2 => (want_int(rt, &args[0], "range start")?, want_int(rt, &args[1], "range stop")?, 1i64),
        _ => (
            want_int(rt, &args[0], "range start")?,
            want_int(rt, &args[1], "range stop")?,
            want_int(rt, &args[2], "range step")?,
        ),
    };
    if step == 0 {
        return Err(rt.fail("range() step cannot be zero"));
    }
    let (s, e, st) = (start as i128, stop as i128, step as i128);
    let count: i128 = if st > 0 {
        if s >= e {
            0
        } else {
            (e - s - 1) / st + 1
        }
    } else if s <= e {
        0
    } else {
        (s - e - 1) / (-st) + 1
    };
    if count > MAX_COLLECTION as i128 {
        return Err(rt.fail(format!("range() would create too many items (limit {})", MAX_COLLECTION)));
    }
    Ok((s, st, count))
}

pub(crate) fn is_range_builtin(v: &Value) -> bool {
    match v {
        Value::NativeFn { func, .. } => *func as usize == builtin_range as NativeImpl as usize,
        _ => false,
    }
}

fn builtin_range(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    let (s, st, count) = range_spec(rt, &args)?;
    let mut out = Vec::with_capacity(count as usize);
    let mut v = s;
    for _ in 0..count {
        out.push(Value::Int(v as i64));
        v += st;
    }
    Ok(Value::array(out))
}