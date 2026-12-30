use super::super::helpers::{arity, collect_iterable, exact, want_int, want_str};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::cmp::Ordering;
use std::rc::Rc;

pub(super) const METHODS: &[&str] = &[
    "append", "push", "pop", "insert", "remove", "clear", "contains", "index", "join", "slice",
    "sort", "reverse", "copy", "extend", "count",
];

fn array_pop(
    rt: &Runtime,
    a: &Rc<std::cell::RefCell<Vec<Value>>>,
    idx: Option<Value>,
) -> ExecResult<Value> {
    let mut arr = a.borrow_mut();
    if arr.is_empty() {
        return Err(rt.fail("pop from empty array"));
    }
    let pos = match idx {
        None => arr.len() - 1,
        Some(v) => {
            let i = want_int(rt, &v, "pop index")?;
            let n = arr.len() as i64;
            let p = if i < 0 { i + n } else { i };
            if p < 0 || p >= n {
                return Err(rt.fail(format!(
                    "pop index {} out of range (length {})",
                    i,
                    arr.len()
                )));
            }
            p as usize
        }
    };
    Ok(arr.remove(pos))
}

pub(super) fn call(
    rt: &mut Runtime,
    a: &Rc<std::cell::RefCell<Vec<Value>>>,
    name: &str,
    args: Vec<Value>,
) -> Option<ExecResult<Value>> {
    if !METHODS.contains(&name) {
        return None;
    }
    Some((|| match name {
        "append" | "push" => {
            exact(rt, "array.append", &args, 1)?;
            a.borrow_mut().push(args[0].clone());
            Ok(Value::Null)
        }
        "pop" => {
            arity(rt, "array.pop", &args, 0, 1)?;
            array_pop(rt, a, args.into_iter().next())
        }
        "insert" => {
            exact(rt, "array.insert", &args, 2)?;
            let i = want_int(rt, &args[0], "insert index")?;
            let mut arr = a.borrow_mut();
            let n = arr.len() as i64;
            let p = if i < 0 { (n + i).max(0) } else { i.min(n) };
            arr.insert(p as usize, args[1].clone());
            Ok(Value::Null)
        }
        "remove" => {
            exact(rt, "array.remove", &args, 1)?;
            let mut arr = a.borrow_mut();
            if let Some(pos) = arr.iter().position(|v| values_equal(v, &args[0])) {
                arr.remove(pos);
                Ok(Value::Null)
            } else {
                Err(rt.fail(format!("array.remove: value {} not found", args[0].repr())))
            }
        }
        "clear" => {
            exact(rt, "array.clear", &args, 0)?;
            a.borrow_mut().clear();
            Ok(Value::Null)
        }
        "contains" => {
            exact(rt, "array.contains", &args, 1)?;
            Ok(Value::Bool(
                a.borrow().iter().any(|v| values_equal(v, &args[0])),
            ))
        }
        "index" => {
            exact(rt, "array.index", &args, 1)?;
            a.borrow()
                .iter()
                .position(|v| values_equal(v, &args[0]))
                .map(|i| Value::Int(i as i64))
                .ok_or_else(|| rt.fail(format!("array.index: value {} not found", args[0].repr())))
        }
        "count" => {
            exact(rt, "array.count", &args, 1)?;
            let n = a
                .borrow()
                .iter()
                .filter(|v| values_equal(v, &args[0]))
                .count();
            Ok(Value::Int(n as i64))
        }
        "join" => {
            arity(rt, "array.join", &args, 0, 1)?;
            let sep = match args.first() {
                Some(v) => want_str(rt, v, "join separator")?.to_string(),
                None => String::new(),
            };
            let arr = a.borrow();
            let mut out = String::new();
            for (i, v) in arr.iter().enumerate() {
                if i > 0 {
                    out.push_str(&sep);
                }
                match v {
                    Value::Str(s) => out.push_str(s),
                    other => {
                        return Err(rt.fail(format!(
                            "array.join expects string items, got '{}' at index {}",
                            other.type_name(),
                            i
                        )))
                    }
                }
            }
            Ok(Value::str(out))
        }
        "slice" => {
            arity(rt, "array.slice", &args, 1, 2)?;
            let arr = a.borrow();
            let n = arr.len() as i64;
            let norm = |v: i64| -> usize {
                let x = if v < 0 { v + n } else { v };
                x.clamp(0, n) as usize
            };
            let s = norm(want_int(rt, &args[0], "slice start")?);
            let e = if args.len() == 2 {
                norm(want_int(rt, &args[1], "slice end")?)
            } else {
                arr.len()
            };
            Ok(Value::array(if s < e {
                arr[s..e].to_vec()
            } else {
                Vec::new()
            }))
        }
        "sort" => {
            exact(rt, "array.sort", &args, 0)?;
            let mut arr = a.borrow_mut();
            let mut error: Option<String> = None;
            arr.sort_by(|x, y| match compare_values(x, y) {
                Ok(o) => o,
                Err(e) => {
                    if error.is_none() {
                        error = Some(e);
                    }
                    Ordering::Equal
                }
            });
            drop(arr);
            if let Some(e) = error {
                Err(rt.fail(e))
            } else {
                Ok(Value::Null)
            }
        }
        "reverse" => {
            exact(rt, "array.reverse", &args, 0)?;
            a.borrow_mut().reverse();
            Ok(Value::Null)
        }
        "copy" => {
            exact(rt, "array.copy", &args, 0)?;
            Ok(Value::array(a.borrow().clone()))
        }
        "extend" => {
            exact(rt, "array.extend", &args, 1)?;
            let extra = collect_iterable(rt, &args[0])?;
            a.borrow_mut().extend(extra);
            Ok(Value::Null)
        }
        _ => unreachable!(),
    })())
}
