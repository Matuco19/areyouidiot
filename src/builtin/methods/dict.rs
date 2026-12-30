use super::super::helpers::{arity, exact};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

pub(super) const METHODS: &[&str] = &[
    "keys", "values", "items", "get", "set", "has", "remove", "clear", "copy", "update",
];

pub(super) fn call(
    rt: &mut Runtime,
    d: &Rc<std::cell::RefCell<Dict>>,
    name: &str,
    args: Vec<Value>,
) -> Option<ExecResult<Value>> {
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
            Ok(d.borrow()
                .get(&key)
                .cloned()
                .unwrap_or_else(|| args.get(1).cloned().unwrap_or(Value::Null)))
        }
        "set" => {
            exact(rt, "dict.set", &args, 2)?;
            let key = key_from_value(&args[0]).map_err(|e| rt.fail(e))?;
            d.borrow_mut().insert(key, args[1].clone());
            Ok(Value::Null)
        }
        "update" => {
            exact(rt, "dict.update", &args, 1)?;
            match &args[0] {
                Value::Dict(other) => {
                    let updates: Vec<(Key, Value)> = other
                        .borrow()
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    let mut this = d.borrow_mut();
                    for (k, v) in updates {
                        this.insert(k, v);
                    }
                }
                Value::Array(pairs) => {
                    let mut updates = Vec::new();
                    for p in pairs.borrow().iter() {
                        match p {
                            Value::Array(kv) if kv.borrow().len() == 2 => {
                                let kvb = kv.borrow();
                                updates.push((
                                    key_from_value(&kvb[0]).map_err(|e| rt.fail(e))?,
                                    kvb[1].clone(),
                                ));
                            }
                            other => {
                                return Err(rt.fail(format!(
                                    "dict.update expects [key, value] pairs, got '{}'",
                                    other.type_name()
                                )))
                            }
                        }
                    }
                    let mut this = d.borrow_mut();
                    for (k, v) in updates {
                        this.insert(k, v);
                    }
                }
                other => {
                    return Err(rt.fail(format!("dict.update cannot read '{}'", other.type_name())))
                }
            }
            Ok(Value::Null)
        }
        "clear" => {
            exact(rt, "dict.clear", &args, 0)?;
            d.borrow_mut().clear();
            Ok(Value::Null)
        }
        "remove" => {
            exact(rt, "dict.remove", &args, 1)?;
            let key = key_from_value(&args[0]).map_err(|e| rt.fail(e))?;
            d.borrow_mut()
                .remove(&key)
                .ok_or_else(|| rt.fail(format!("dict.remove: key {} not found", args[0].repr())))
        }
        "copy" => {
            exact(rt, "dict.copy", &args, 0)?;
            Ok(Value::dict(d.borrow().copy_dict()))
        }
        _ => unreachable!(),
    })())
}
