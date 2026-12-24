use super::super::helpers::{exact, arity, want_str};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

pub(super) const METHODS: &[&str] = &[
    "upper", "lower", "trim", "strip", "split", "replace", 
    "contains", "starts_with",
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
        "trim" | "strip" => {
            arity(rt, "str.trim", &args, 0, 1)?;
            let out = match args.first() {
                None => s.trim().to_string(),
                Some(v) => {
                    let cut = want_str(rt, v, "trim characters")?;
                    s.trim_matches(|c| cut.contains(c)).to_string()
                }
            };
            Ok(Value::str(out))
        }
        "split" => {
            arity(rt, "str.split", &args, 0, 1)?;
            let parts: Vec<Value> = match args.first() {
                None => s.split_whitespace().map(Value::str).collect(),
                Some(v) => {
                    let sep = want_str(rt, v, "split separator")?;
                    if sep.is_empty() {
                        return Err(rt.fail("str.split() separator cannot be empty"));
                    }
                    s.split(&*sep).map(Value::str).collect()
                }
            };
            Ok(Value::array(parts))
        }
        "replace" => {
            exact(rt, "str.replace", &args, 2)?;
            let old = want_str(rt, &args[0], "old substring")?;
            let new = want_str(rt, &args[1], "new substring")?;
            Ok(Value::str(s.replace(&*old, &new)))
        }
        "contains" => {
            exact(rt, "str.contains", &args, 1)?;
            let sub = want_str(rt, &args[0], "substring")?;
            Ok(Value::Bool(s.contains(&*sub)))
        }
        "starts_with" => {
            exact(rt, "str.starts_with", &args, 1)?;
            let sub = want_str(rt, &args[0], "prefix")?;
            Ok(Value::Bool(s.starts_with(&*sub)))
        }
    _ => unreachable!(),
    })())
}
