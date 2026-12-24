use super::super::helpers::{NativeEntry, set_functions, exact, want_float, arity};
use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("math");
    m.set("pi", Value::Float(std::f64::consts::PI));
    m.set("e", Value::Float(std::f64::consts::E));
    m.set("tau", Value::Float(std::f64::consts::TAU));
    m.set("inf", Value::Float(f64::INFINITY));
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