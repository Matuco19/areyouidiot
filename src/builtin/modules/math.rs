use super::super::helpers::{NativeEntry, set_functions};
use crate::runtime::Runtime;
use crate::value::*;
use std::rc::Rc;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("math");
    m.set("pi", Value::Float(std::f64::consts::PI));
    m.set("e", Value::Float(std::f64::consts::E));
    m.set("tau", Value::Float(std::f64::consts::TAU));
    m.set("inf", Value::Float(f64::INFINITY));
    let funcs: &[NativeEntry] = &[
    ];
    set_functions(&m, funcs);
    m
}