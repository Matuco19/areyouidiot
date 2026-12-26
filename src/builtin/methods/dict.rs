use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use super::super::helpers::{exact, arity};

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
        "has" => {
            exact(rt, "dict.has", &args, 1)?;
            let key = key_from_value(&args[0]).map_err(|e| rt.fail(e))?;
            Ok(Value::Bool(d.borrow().contains_key(&key)))
        }
        "get" => {
            arity(rt, "dict.get", &args, 1, 2)?;
            let key = key_from_value(&args[0]).map_err(|e| rt.fail(e))?;
            Ok(d.borrow().get(&key).cloned().unwrap_or_else(|| args.get(1).cloned().unwrap_or(Value::Null)))
        }
        "set" => {
            exact(rt, "dict.set", &args, 2)?;
            let key = key_from_value(&args[0]).map_err(|e| rt.fail(e))?;
            d.borrow_mut().insert(key, args[1].clone());
            Ok(Value::Null)
        }
        _ => unreachable!(),
    })())
}
