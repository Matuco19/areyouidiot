mod array;
mod string;
mod dict;

use crate::runtime::{ExecResult, Runtime};
use crate::value::*;

pub fn has_method(obj: &Value, name: &str) -> bool {
    match obj {
        Value::Array(_) => array::METHODS.contains(&name),
        Value::Str(_) => string::METHODS.contains(&name),
        Value::Dict(_) => dict::METHODS.contains(&name),
        _ => false,
    }
}

pub fn call_method(rt: &mut Runtime, receiver: &Value, name: &str, args: Vec<Value>) -> Option<ExecResult<Value>> {
    match receiver {
        Value::Array(a) => array::call(rt, a, name, args),
        Value::Str(s) => string::call(rt, s, name, args),
        Value::Dict(d) => dict::call(rt, d, name, args),
        _ => None,
    }
}
