use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use super::super::helpers::exact;

pub(super) const METHODS: &[&str] = &["keys", "values", "items", "get", "set", "has", "remove", "clear", "copy", "update"];

pub(super) fn call(rt: &mut Runtime, d: &Rc<std::cell::RefCell<Dict>>, name: &str, args: Vec<Value>) -> Option<ExecResult<Value>> {
    if !METHODS.contains(&name) {
        return None;
    }
    Some((|| match name {
        "keys" => {
            exact(rt, "dict.keys", &args, 0)?;
            Ok(Value::array(d.borrow().keys()))
        }
        "values" => {
            exact(rt, "dict.values", &args, 0)?;
            Ok(Value::array(d.borrow().values()))
        }
        "items" => {
            exact(rt, "dict.items", &args, 0)?;
            let pairs: Vec<Value> = d
                .borrow()
                .iter()
                .map(|(k, v)| Value::array(vec![key_to_value(k), v.clone()]))
                .collect();
            Ok(Value::array(pairs))
        }
        _ => unreachable!(),
    })())
}
