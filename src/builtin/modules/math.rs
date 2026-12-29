use super::super::helpers::{NativeEntry, set_functions, exact, want_float, arity, float_to_i64, collect_iterable, want_int};
use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use std::cmp::Ordering;
use crate::bigint::BigInt;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("math");
    m.set("pi", Value::Float(std::f64::consts::PI));
    m.set("e", Value::Float(std::f64::consts::E));
    m.set("tau", Value::Float(std::f64::consts::TAU));
    m.set("inf", Value::Float(f64::INFINITY));
    m.set("nan", Value::Float(f64::NAN));
    let funcs: &[NativeEntry] = &[
        ("sqrt", math_sqrt),
        ("sin", math_sin),
        ("cos", math_cos),
        ("tan", math_tan),
        ("asin", math_asin),
        ("acos", math_acos),
        ("atan", math_atan),
        ("exp", math_exp),
        ("log", math_log),
        ("log10", math_log10),
        ("log2", math_log2),
        ("pow", math_pow),
        ("atan2", math_atan2),
        ("isnan", math_isnan),
        ("isinf", math_isinf),
        ("floor", math_floor),
        ("ceil", math_ceil),
        ("median", math_median),
        ("factorial", math_factorial),
        ("trunc", math_trunc),
        ("mean", math_mean),
        ("gcd", math_gcd),
        ("lcm", math_lcm),
        ("degrees", math_degrees),
        ("radians", math_radians),
        ("hypot", math_hypot),
        ("cbrt", math_cbrt),
        ("isclose", math_isclose),
    ];
    set_functions(&m, funcs);
    m
}

fn float_fn(rt: &Runtime, args: &[Value], name: &str, f: fn(f64) -> f64) -> ExecResult<Value> {
    exact(rt, name, args, 1)?;
    let x = want_float(rt, &args[0], name)?;
    Ok(Value::Float(f(x)))
}

fn math_sqrt(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.sqrt", f64::sqrt)
}
fn math_sin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.sin", f64::sin)
}
fn math_cos(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.cos", f64::cos)
}
fn math_tan(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.tan", f64::tan)
}

fn math_asin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.asin", f64::asin)
}
fn math_acos(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.acos", f64::acos)
}
fn math_atan(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.atan", f64::atan)
}
fn math_exp(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.exp", f64::exp)
}

fn math_log(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "math.log", &args, 1, 2)?;
    let x = want_float(rt, &args[0], "math.log")?;
    let out = if args.len() == 2 {
        let b = want_float(rt, &args[1], "math.log base")?;
        x.ln() / b.ln()
    } else {
        x.ln()
    };
    Ok(Value::Float(out))
}
fn math_log10(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.log10", f64::log10)
}
fn math_log2(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.log2", f64::log2)
}

fn math_pow(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.pow", &args, 2)?;
    Ok(Value::Float(want_float(rt, &args[0], "math.pow")?.powf(want_float(rt, &args[1], "math.pow")?)))
}
fn math_atan2(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.atan2", &args, 2)?;
    Ok(Value::Float(want_float(rt, &args[0], "math.atan2")?.atan2(want_float(rt, &args[1], "math.atan2")?)))
}
fn math_isnan(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.isnan", &args, 1)?;
    Ok(Value::Bool(want_float(rt, &args[0], "math.isnan")?.is_nan()))
}
fn math_isinf(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.isinf", &args, 1)?;
    Ok(Value::Bool(want_float(rt, &args[0], "math.isinf")?.is_infinite()))
}

fn math_floor(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.floor", &args, 1)?;
    let x = want_float(rt, &args[0], "math.floor")?.floor();
    Ok(match float_to_i64(x) {
        Some(i) => Value::Int(i),
        None => Value::Float(x),
    })
}

fn math_ceil(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.ceil", &args, 1)?;
    let x = want_float(rt, &args[0], "math.ceil")?.ceil();
    Ok(match float_to_i64(x) {
        Some(i) => Value::Int(i),
        None => Value::Float(x),
    })
}

fn numeric_items(rt: &Runtime, values: &[Value], name: &str) -> ExecResult<Vec<Value>> {
    let mut out = Vec::with_capacity(values.len());
    for v in values {
        if !matches!(v, Value::Int(_) | Value::Float(_) | Value::Big(_)) {
            return Err(rt.fail(format!(
                "{} expects numbers, got '{}'",
                name,
                v.type_name()
            )));
        }
        out.push(v.clone());
    }
    Ok(out)
}

fn sort_numeric(rt: &Runtime, items: &mut [Value]) -> ExecResult<()> {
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
    match error {
        Some(e) => Err(rt.fail(format!("math: {}", e))),
        None => Ok(()),
    }
}

fn math_median(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.median", &args, 1)?;
    let items = collect_iterable(rt, &args[0])?;
    if items.is_empty() {
        return Err(rt.fail("math.median() argument is empty"));
    }
    let mut nums = numeric_items(rt, &items, "math.median")?;
    sort_numeric(rt, &mut nums)?;
    let n = nums.len();
    if n % 2 == 1 {
        Ok(nums[n / 2].clone())
    } else {
        let a = want_float(rt, &nums[n / 2 - 1], "math.median")?;
        let b = want_float(rt, &nums[n / 2], "math.median")?;
        Ok(Value::Float((a + b) / 2.0))
    }
}

fn math_factorial(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.factorial", &args, 1)?;
    let n = want_int(rt, &args[0], "math.factorial argument")?;
    if n < 0 {
        return Err(rt.fail("math.factorial() expects a non-negative integer"));
    }
    if n > 5000 {
        return Err(rt.fail("math.factorial() argument is too large (limit 5000)"));
    }
    if n <= 20 {
        let mut acc: i64 = 1;
        for i in 2..=n {
            acc *= i;
        }
        return Ok(Value::Int(acc));
    }
    let mut acc = BigInt::from_i64(1);
    for i in 2..=n {
        acc = acc.mul(&BigInt::from_i64(i));
    }
    Ok(Value::Big(Rc::new(acc)))
}

fn math_trunc(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.trunc", &args, 1)?;
    let x = want_float(rt, &args[0], "math.trunc")?.trunc();
    Ok(match float_to_i64(x) {
        Some(i) => Value::Int(i),
        None => Value::Float(x),
    })
}

fn math_mean(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "math.mean", &args, 1)?;
    let items = collect_iterable(rt, &args[0])?;
    if items.is_empty() {
        return Err(rt.fail("math.mean() argument is empty"));
    }
    let nums = numeric_items(rt, &items, "math.mean")?;
    let mut sum = 0.0f64;
    for v in &nums {
        sum += want_float(rt, v, "math.mean")?;
    }
    Ok(Value::Float(sum / nums.len() as f64))
}

fn bigint_from_u128(value: u128) -> Value {
    if value <= i64::MAX as u128 {
        Value::Int(value as i64)
    } else {
        match BigInt::parse_dec(&value.to_string()) {
            Some(b) => Value::Big(Rc::new(b)),
            None => Value::Int(i64::MAX),
        }
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn math_gcd(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "math.gcd", &args, 1, usize::MAX)?;
    let mut acc: u128 = 0;
    for v in &args {
        let i = want_int(rt, v, "math.gcd argument")? as i128;
        let abs = i.unsigned_abs();
        acc = gcd_u128(acc, abs);
    }
    Ok(bigint_from_u128(acc))
}

fn math_lcm(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "math.lcm", &args, 1, usize::MAX)?;
    let mut acc: u128 = 1;
    let mut seen = false;
    for v in &args {
        let i = want_int(rt, v, "math.lcm argument")? as i128;
        let abs = i.unsigned_abs();
        if abs == 0 {
            return Ok(Value::Int(0));
        }
        let g = gcd_u128(acc, abs);
        acc = (acc / g).checked_mul(abs).ok_or_else(|| {
            rt.fail("math.lcm result is too large (overflow)")
        })?;
        seen = true;
    }
    if !seen {
        return Ok(Value::Int(0));
    }
    Ok(bigint_from_u128(acc))
}

fn math_degrees(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.degrees", f64::to_degrees)
}
fn math_radians(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.radians", f64::to_radians)
}

fn math_isclose(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "math.isclose", &args, 2, 4)?;
    let a = want_float(rt, &args[0], "math.isclose first argument")?;
    let b = want_float(rt, &args[1], "math.isclose second argument")?;
    let rel_tol = match args.get(2) {
        Some(v) => want_float(rt, v, "rel_tol")?,
        None => 1e-9,
    };
    let abs_tol = match args.get(3) {
        Some(v) => want_float(rt, v, "abs_tol")?,
        None => 0.0,
    };
    if rel_tol < 0.0 || abs_tol < 0.0 {
        return Err(rt.fail("math.isclose() tolerances cannot be negative"));
    }
    if a == b {
        return Ok(Value::Bool(true));
    }
    if a.is_nan() || b.is_nan() {
        return Ok(Value::Bool(false));
    }
    let diff = (a - b).abs();
    let scale = a.abs().max(b.abs());
    Ok(Value::Bool(diff <= (rel_tol * scale).max(abs_tol)))
}

fn math_cbrt(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    float_fn(rt, &args, "math.cbrt", f64::cbrt)
}

fn math_hypot(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "math.hypot", &args, 1, usize::MAX)?;
    let mut acc = 0.0f64;
    for v in &args {
        let x = want_float(rt, v, "math.hypot")?;
        acc = acc.hypot(x);
    }
    Ok(Value::Float(acc))
}