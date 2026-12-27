use super::helpers::{
    arity, NativeEntry, want_int, MAX_COLLECTION, exact, collect_iterable, want_str, float_to_i64, want_float
};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::io::Write;
use std::rc::Rc;
use crate::bigint::BigInt;
use std::cmp::Ordering;

pub(super) const FUNCTIONS: &[NativeEntry] = &[
    ("print", builtin_print),
    ("range", builtin_range),
    ("len", builtin_len),
    ("str", builtin_str),
    ("type", builtin_type),
    ("abs", builtin_abs),
    ("input", builtin_input),
    ("bool", builtin_bool),
    ("min", builtin_min),
    ("max", builtin_max),
    ("sum", builtin_sum),
    ("zip", builtin_zip),
    ("int", builtin_int),
    ("map", builtin_map),
    ("filter", builtin_filter),
    ("bigint", builtin_bigint),
    ("sort", builtin_sort),
    ("reverse", builtin_reverse),
    ("assert", builtin_assert),
    ("ord", builtin_ord),
    ("chr", builtin_chr),
    ("any", builtin_any),
    ("all", builtin_all),
    ("dict", builtin_dict),
    ("float", builtin_float),
    ("enumerate", builtin_enumerate),
    ("repr", builtin_repr),
    ("reduce", builtin_reduce),
    ("round", builtin_round),
    ("err", builtin_err),
    ("todo", builtin_todo),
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

fn builtin_len(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "len", &args, 1)?;
    let n = match &args[0] {
        Value::Str(s) => s.chars().count(),
        Value::Array(a) => a.borrow().len(),
        Value::Dict(d) => d.borrow().len(),
        Value::Module(m) => m.len(),
        other => return Err(rt.fail(format!("len() does not support '{}'", other.type_name()))),
    };
    Ok(Value::Int(n as i64))
}

fn builtin_str(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "str", &args, 0, 1)?;
    Ok(Value::str(args.first().map(|v| v.display()).unwrap_or_default()))
}

fn builtin_type(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "type", &args, 1)?;
    Ok(Value::str(args[0].type_name()))
}

fn builtin_abs(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "abs", &args, 1)?;
    match &args[0] {
        Value::Int(i) => match i.checked_abs() {
            Some(v) => Ok(Value::Int(v)),
            None => Ok(Value::Big(Rc::new(BigInt::from_i64(*i).abs()))),
        },
        Value::Float(f) => Ok(Value::Float(f.abs())),
        Value::Big(b) => Ok(Value::Big(Rc::new(b.abs()))),
        other => Err(rt.fail(format!("abs() does not support '{}'", other.type_name()))),
    }
}

fn builtin_input(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "input", &args, 0, 1)?;
    if let Some(prompt) = args.first() {
        let prompt = prompt.display();
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        lock.write_all(prompt.as_bytes()).map_err(|e| rt.fail(format!("cannot write prompt: {}", e)))?;
        lock.flush().map_err(|e| rt.fail(format!("cannot flush prompt: {}", e)))?;
    }
    let mut line = String::new();
    let n = std::io::stdin().read_line(&mut line).map_err(|e| rt.fail(format!("cannot read stdin: {}", e)))?;
    if n == 0 {
        return Ok(Value::Null);
    }
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
    Ok(Value::str(line))
}

fn builtin_bool(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "bool", &args, 0, 1)?;
    Ok(Value::Bool(args.first().map(|v| v.truthy()).unwrap_or(false)))
}

fn minmax(rt: &mut Runtime, args: Vec<Value>, is_min: bool) -> ExecResult<Value> {
    let name = if is_min { "min" } else { "max" };
    arity(rt, name, &args, 1, usize::MAX)?;
    let items: Vec<Value> = if args.len() == 1 {
        collect_iterable(rt, &args[0])?
    } else {
        args
    };
    let mut best = items.first().ok_or_else(|| rt.fail(format!("{}() argument is empty", name)))?;
    for v in items.iter().skip(1) {
        let ord = compare_values(v, best).map_err(|e| rt.fail(e))?;
        if (is_min && ord == Ordering::Less) || (!is_min && ord == Ordering::Greater) {
            best = v;
        }
    }
    Ok(best.clone())
}

fn builtin_min(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    minmax(rt, args, true)
}

fn builtin_max(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    minmax(rt, args, false)
}

fn builtin_sum(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "sum", &args, 1, 2)?;
    let items = collect_iterable(rt, &args[0])?;
    let mut acc = args.get(1).cloned().unwrap_or(Value::Int(0));
    for v in items {
        acc = rt.add_values(acc, v)?;
    }
    Ok(acc)
}

fn builtin_zip(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "zip", &args, 1, usize::MAX)?;
    let mut lists = Vec::with_capacity(args.len());
    for a in &args {
        lists.push(collect_iterable(rt, a)?);
    }
    let n = lists.iter().map(|l| l.len()).min().unwrap_or(0);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let row = lists.iter().map(|l| l[i].clone()).collect();
        out.push(Value::array(row));
    }
    Ok(Value::array(out))
}

pub(super) fn parse_bigint_text(text: &str, base: Option<u32>) -> Result<BigInt, String> {
    let raw = text.trim();
    if raw.is_empty() {
        return Err("empty string is not a valid bigint".into());
    }
    let (neg, body) = match raw.as_bytes()[0] {
        b'-' => (true, &raw[1..]),
        b'+' => (false, &raw[1..]),
        _ => (false, raw),
    };
    let (radix, digits) = match base {
        Some(b) => {
            if !(2..=36).contains(&b) {
                return Err("base must be between 2 and 36".into());
            }
            (b, body)
        }
        None => {
            let lower = body.to_ascii_lowercase();
            if lower.starts_with("0x") {
                (16, &body[2..])
            } else if lower.starts_with("0b") {
                (2, &body[2..])
            } else if lower.starts_with("0o") {
                (8, &body[2..])
            } else {
                (10, body)
            }
        }
    };
    let mut signed = String::new();
    if neg {
        signed.push('-');
    }
    signed.push_str(digits);
    BigInt::parse_digits(&signed, radix).ok_or_else(|| format!("'{}' is not a valid base-{} integer", text.trim(), radix))
}

fn builtin_int(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "int", &args, 0, 2)?;
    if args.is_empty() {
        return Ok(Value::Int(0));
    }
    if args.len() == 2 {
        let s = want_str(rt, &args[0], "first argument to int()")?;
        let base = want_int(rt, &args[1], "base")?;
        if !(2..=36).contains(&base) {
            return Err(rt.fail("int() base must be between 2 and 36"));
        }
        let b = parse_bigint_text(&s, Some(base as u32)).map_err(|e| rt.fail(e))?;
        return b
            .to_i64()
            .map(Value::Int)
            .ok_or_else(|| rt.fail("integer is too large for int; use bigint()"));
    }
    match &args[0] {
        Value::Int(i) => Ok(Value::Int(*i)),
        Value::Big(b) => b
            .to_i64()
            .map(Value::Int)
            .ok_or_else(|| rt.fail("bigint is too large for int; use bigint()")),
        Value::Float(f) => float_to_i64(*f)
            .map(Value::Int)
            .ok_or_else(|| rt.fail("cannot convert float to int (non-finite or out of range)")),
        Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
        Value::Str(s) => {
            let text: String = s.trim().chars().filter(|&c| c != '_').collect();
            if text.is_empty() {
                return Err(rt.fail("int() cannot parse an empty string"));
            }
            if let Ok(i) = text.parse::<i64>() {
                return Ok(Value::Int(i));
            }
            match BigInt::parse_dec(&text) {
                Some(b) => b
                    .to_i64()
                    .map(Value::Int)
                    .ok_or_else(|| rt.fail("integer literal is too large for int; use bigint()")),
                None => Err(rt.fail(format!("int() cannot parse '{}'", s))),
            }
        }
        other => Err(rt.fail(format!("int() cannot convert '{}'", other.type_name()))),
    }
}

fn builtin_map(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "map", &args, 2)?;
    let f = args[0].clone();
    if !f.is_callable() {
        return Err(rt.fail("map() first argument must be callable"));
    }
    let items = collect_iterable(rt, &args[1])?;
    let mut out = Vec::with_capacity(items.len());
    for v in items {
        out.push(rt.call_from_builtin(f.clone(), vec![v])?);
    }
    Ok(Value::array(out))
}

fn builtin_filter(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "filter", &args, 2)?;
    let f = args[0].clone();
    if !f.is_callable() {
        return Err(rt.fail("filter() first argument must be callable"));
    }
    let items = collect_iterable(rt, &args[1])?;
    let mut out = Vec::new();
    for v in items {
        if rt.call_from_builtin(f.clone(), vec![v.clone()])?.truthy() {
            out.push(v);
        }
    }
    Ok(Value::array(out))
}

fn builtin_bigint(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "bigint", &args, 0, 2)?;
    if args.is_empty() {
        return Ok(Value::Big(Rc::new(BigInt::zero())));
    }
    let base = if args.len() == 2 {
        let b = want_int(rt, &args[1], "base")?;
        if !(2..=36).contains(&b) {
            return Err(rt.fail("bigint() base must be between 2 and 36"));
        }
        Some(b as u32)
    } else {
        None
    };
    let out = match &args[0] {
        Value::Big(b) => (**b).clone(),
        Value::Int(i) => BigInt::from_i64(*i),
        Value::Bool(b) => BigInt::from_i64(if *b { 1 } else { 0 }),
        Value::Float(f) => {
            if !f.is_finite() {
                return Err(rt.fail("cannot convert a non-finite float to bigint"));
            }
            let text = format!("{:.0}", f.trunc());
            BigInt::parse_dec(&text).ok_or_else(|| rt.fail("cannot convert float to bigint"))?
        }
        Value::Str(s) => parse_bigint_text(&s, base).map_err(|e| rt.fail(e))?,
        other => return Err(rt.fail(format!("bigint() cannot convert '{}'", other.type_name()))),
    };
    Ok(Value::Big(Rc::new(out)))
}

fn builtin_sort(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "sort", &args, 1, 2)?;
    let mut items = collect_iterable(rt, &args[0])?;
    if let Some(rev) = args.get(1) {
        if !matches!(rev, Value::Bool(_)) {
            return Err(rt.fail("sort() second argument must be a bool (reverse)"));
        }
    }
    let mut error: Option<String> = None;
    items.sort_by(|a, b| match compare_values(a, b) {
        Ok(o) => o,
        Err(e) => {
            if error.is_none() {
                error = Some(e);
            }
            Ordering::Equal
        }
    });
    if let Some(e) = error {
        return Err(rt.fail(e));
    }
    if matches!(args.get(1), Some(Value::Bool(true))) {
        items.reverse();
    }
    Ok(Value::array(items))
}

fn builtin_reverse(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "reverse", &args, 1)?;
    match &args[0] {
        Value::Str(s) => Ok(Value::str(s.chars().rev().collect::<String>())),
        _ => {
            let mut items = collect_iterable(rt, &args[0])?;
            items.reverse();
            Ok(Value::array(items))
        }
    }
}

fn builtin_assert(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "assert", &args, 1, 2)?;
    if args[0].truthy() {
        return Ok(Value::Null);
    }
    let msg = args.get(1).map(|v| v.display()).unwrap_or_else(|| "assertion failed".to_string());
    Err(rt.fail(format!("assertion failed: {}", msg)))
}

fn builtin_ord(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "ord", &args, 1)?;
    let s = want_str(rt, &args[0], "argument to ord()")?;
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(Value::Int(c as i64)),
        _ => Err(rt.fail("ord() expects a string of length 1")),
    }
}

fn builtin_chr(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "chr", &args, 1)?;
    let n = want_int(rt, &args[0], "argument to chr()")?;
    let c = u32::try_from(n).ok().and_then(char::from_u32).ok_or_else(|| rt.fail("chr() argument is not a valid Unicode code point"))?;
    Ok(Value::str(c.to_string()))
}

fn builtin_any(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "any", &args, 1)?;
    Ok(Value::Bool(collect_iterable(rt, &args[0])?.iter().any(|v| v.truthy())))
}

fn builtin_all(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "all", &args, 1)?;
    Ok(Value::Bool(collect_iterable(rt, &args[0])?.iter().all(|v| v.truthy())))
}

fn builtin_dict(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "dict", &args, 0, 1)?;
    let mut d = Dict::new();
    if let Some(arg) = args.first() {
        match arg {
            Value::Dict(src) => d = src.borrow().copy_dict(),
            Value::Array(pairs) => {
                for p in pairs.borrow().iter() {
                    match p {
                        Value::Array(kv) if kv.borrow().len() == 2 => {
                            let kvb = kv.borrow();
                            let key = key_from_value(&kvb[0]).map_err(|e| rt.fail(e))?;
                            d.insert(key, kvb[1].clone());
                        }
                        other => {
                            return Err(rt.fail(format!(
                                "dict() expects an array of [key, value] pairs, got '{}'",
                                other.type_name()
                            )))
                        }
                    }
                }
            }
            other => return Err(rt.fail(format!("dict() cannot build from '{}'", other.type_name()))),
        }
    }
    Ok(Value::dict(d))
}

fn builtin_float(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "float", &args, 0, 1)?;
    if args.is_empty() {
        return Ok(Value::Float(0.0));
    }
    match &args[0] {
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::Int(i) => Ok(Value::Float(*i as f64)),
        Value::Big(b) => Ok(Value::Float(b.to_f64())),
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        Value::Str(s) => {
            let text: String = s.trim().chars().filter(|&c| c != '_').collect();
            text.parse::<f64>()
                .map(Value::Float)
                .map_err(|_| rt.fail(format!("float() cannot parse '{}'", s)))
        }
        other => Err(rt.fail(format!("float() cannot convert '{}'", other.type_name()))),
    }
}

fn builtin_enumerate(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "enumerate", &args, 1, 2)?;
    let start = args.get(1).map(|v| want_int(rt, v, "enumerate start")).transpose()?.unwrap_or(0);
    let items = collect_iterable(rt, &args[0])?;
    let out = items
        .into_iter()
        .enumerate()
        .map(|(i, v)| Value::array(vec![Value::Int(start + i as i64), v]))
        .collect();
    Ok(Value::array(out))
}

fn builtin_repr(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "repr", &args, 1)?;
    Ok(Value::str(args[0].repr()))
}

fn builtin_reduce(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "reduce", &args, 2, 3)?;
    let f = args[0].clone();
    if !f.is_callable() {
        return Err(rt.fail("reduce() first argument must be callable"));
    }
    let items = collect_iterable(rt, &args[1])?;
    let mut iter = items.into_iter();
    let mut acc = if args.len() == 3 {
        args[2].clone()
    } else {
        iter.next().ok_or_else(|| rt.fail("reduce() of empty sequence with no initial value"))?
    };
    for v in iter {
        acc = rt.call_from_builtin(f.clone(), vec![acc, v])?;
    }
    Ok(acc)
}

fn builtin_round(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "round", &args, 1, 2)?;
    let x = want_float(rt, &args[0], "round")?;
    if args.len() == 2 {
        let digits = want_int(rt, &args[1], "digits")?;
        let factor = 10f64.powi(digits.clamp(-300, 300) as i32);
        return Ok(Value::Float((x * factor).round() / factor));
    }
    let r = x.round();
    Ok(match float_to_i64(r) {
        Some(i) => Value::Int(i),
        None => Value::Float(r),
    })
}


fn builtin_err(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "err", &args, 0, 1)?;
    let msg = args.first().map(|v| v.display()).unwrap_or_else(|| "error".to_string());
    Err(rt.fail(msg))
}

fn builtin_todo(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "todo", &args, 0, 1)?;
    let line = rt.current_line();
    let (file, line_no, col) = rt.location_at(line);
    let msg = match args.first() {
        Some(v) => format!("todo: {}:{}:{}: {}", file, line_no, col, v.display()),
        None => format!("todo: {}:{}:{}", file, line_no, col),
    };
    Err(rt.fail_at(line, msg))
}