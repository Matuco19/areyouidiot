use super::super::helpers::exact;
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

pub(super) const METHODS: &[&str] = &[
    "upper", "lower",
];

pub(super) fn call(rt: &mut Runtime, s: &Rc<str>, name: &str, args: Vec<Value>) -> Option<ExecResult<Value>> {
    if !METHODS.contains(&name) {
        return None;
    }
    Some((|| match name {
        "upper" => {
            exact(rt, "str.upper", &args, 0)?;
            Ok(Value::str(s.to_uppercase()))
        }
        "lower" => {
            exact(rt, "str.lower", &args, 0)?;
            Ok(Value::str(s.to_lowercase()))
        }
    _ => unreachable!(),
    })())
}
