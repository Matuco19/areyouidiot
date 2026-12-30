use super::super::helpers::{arity, collect_iterable, exact, want_int, want_str};
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

pub(super) const METHODS: &[&str] = &[
    "upper",
    "lower",
    "strip",
    "lstrip",
    "rstrip",
    "split",
    "splitLines",
    "replace",
    "contains",
    "startsWith",
    "join",
    "endsWith",
    "find",
    "slice",
    "chars",
    "repeat",
    "isDigit",
    "isAlpha",
    "rfind",
    "count",
    "isAlNum",
    "isNumeric",
    "center",
    "isWhitespace",
    "isUpper",
    "isLower",
    "capitalize",
    "swapcase",
    "title",
    "zfill",
];

pub(super) fn call(
    rt: &mut Runtime,
    s: &Rc<str>,
    name: &str,
    args: Vec<Value>,
) -> Option<ExecResult<Value>> {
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
        "strip" => {
            arity(rt, "str.strip", &args, 0, 1)?;
            let out = match args.first() {
                None => s.trim().to_string(),
                Some(v) => {
                    let cut = want_str(rt, v, "strip characters")?;
                    s.trim_matches(|c| cut.contains(c)).to_string()
                }
            };
            Ok(Value::str(out))
        }
        "lstrip" | "rstrip" => {
            let fname = if name == "lstrip" {
                "str.lstrip"
            } else {
                "str.rstrip"
            };
            arity(rt, fname, &args, 0, 1)?;
            let out = match args.first() {
                None if name == "lstrip" => s.trim_start().to_string(),
                None => s.trim_end().to_string(),
                Some(v) => {
                    let cut = want_str(rt, v, "strip characters")?;
                    if name == "lstrip" {
                        s.trim_start_matches(|c| cut.contains(c)).to_string()
                    } else {
                        s.trim_end_matches(|c| cut.contains(c)).to_string()
                    }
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
        "splitLines" => {
            exact(rt, "str.splitLines", &args, 0)?;
            let mut lines = Vec::new();
            let mut current = String::new();
            let mut chars = s.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '\r' => {
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        lines.push(Value::str(std::mem::take(&mut current)));
                    }
                    '\n' => lines.push(Value::str(std::mem::take(&mut current))),
                    other => current.push(other),
                }
            }
            if !current.is_empty() {
                lines.push(Value::str(current));
            }
            Ok(Value::array(lines))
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
        "startsWith" => {
            exact(rt, "str.startsWith", &args, 1)?;
            let sub = want_str(rt, &args[0], "prefix")?;
            Ok(Value::Bool(s.starts_with(&*sub)))
        }
        "join" => {
            exact(rt, "str.join", &args, 1)?;
            let items = collect_iterable(rt, &args[0])?;
            let mut out = String::new();
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(s);
                }
                match v {
                    Value::Str(piece) => out.push_str(&piece),
                    other => {
                        return Err(rt.fail(format!(
                            "str.join expects string items, got '{}' at index {}",
                            other.type_name(),
                            i
                        )))
                    }
                }
            }
            Ok(Value::str(out))
        }
        "endsWith" => {
            exact(rt, "str.endsWith", &args, 1)?;
            let sub = want_str(rt, &args[0], "suffix")?;
            Ok(Value::Bool(s.ends_with(&*sub)))
        }
        "find" => {
            exact(rt, "str.find", &args, 1)?;
            let sub = want_str(rt, &args[0], "substring")?;
            Ok(Value::Int(char_index_of(s, &sub)))
        }
        "slice" => {
            let chars: Vec<char> = s.chars().collect();
            str_slice(rt, &chars, &args, "str.slice")
        }
        "chars" => {
            exact(rt, "str.chars", &args, 0)?;
            Ok(Value::array(
                s.chars().map(|c| Value::str(c.to_string())).collect(),
            ))
        }
        "repeat" => {
            exact(rt, "str.repeat", &args, 1)?;
            let n = want_int(rt, &args[0], "repeat count")?;
            if n <= 0 || s.is_empty() {
                return Ok(Value::str(""));
            }
            if (s.len() as u128).saturating_mul(n as u128) > 64 * 1024 * 1024 {
                return Err(rt.fail("string repetition is too large (limit 64 MiB)"));
            }
            Ok(Value::str(s.repeat(n as usize)))
        }
        "isDigit" => {
            exact(rt, "str.isDigit", &args, 0)?;
            Ok(Value::Bool(
                !s.is_empty() && s.chars().all(|c| c.is_numeric()),
            ))
        }
        "isAlpha" => {
            exact(rt, "str.isAlpha", &args, 0)?;
            Ok(Value::Bool(
                !s.is_empty() && s.chars().all(|c| c.is_alphabetic()),
            ))
        }
        "rfind" => {
            exact(rt, "str.rfind", &args, 1)?;
            let sub = want_str(rt, &args[0], "substring")?;
            let idx = match s.rfind(&*sub) {
                Some(byte_idx) => s[..byte_idx].chars().count() as i64,
                None => -1,
            };
            Ok(Value::Int(idx))
        }
        "count" => {
            exact(rt, "str.count", &args, 1)?;
            let sub = want_str(rt, &args[0], "substring")?;
            let n = if sub.is_empty() {
                s.chars().count() + 1
            } else {
                s.matches(&*sub).count()
            };
            Ok(Value::Int(n as i64))
        }
        "isAlNum" => {
            exact(rt, "str.isAlNum", &args, 0)?;
            Ok(Value::Bool(
                !s.is_empty() && s.chars().all(|c| c.is_alphanumeric()),
            ))
        }
        "isNumeric" => {
            exact(rt, "str.isNumeric", &args, 0)?;
            Ok(Value::Bool(
                !s.is_empty() && s.chars().all(|c| c.is_numeric()),
            ))
        }
        "isWhitespace" => {
            exact(rt, "str.is_space", &args, 0)?;
            Ok(Value::Bool(
                !s.is_empty() && s.chars().all(|c| c.is_whitespace()),
            ))
        }
        "isUpper" => {
            exact(rt, "str.isUpper", &args, 0)?;
            let mut cased = false;
            let mut ok = true;
            for c in s.chars() {
                if c.is_uppercase() {
                    cased = true;
                } else if c.is_lowercase() {
                    ok = false;
                    break;
                }
            }
            Ok(Value::Bool(cased && ok))
        }
        "isLower" => {
            exact(rt, "str.isLower", &args, 0)?;
            let mut cased = false;
            let mut ok = true;
            for c in s.chars() {
                if c.is_lowercase() {
                    cased = true;
                } else if c.is_uppercase() {
                    ok = false;
                    break;
                }
            }
            Ok(Value::Bool(cased && ok))
        }
        "capitalize" => {
            exact(rt, "str.capitalize", &args, 0)?;
            let mut out = String::with_capacity(s.len());
            let mut chars = s.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                for c in chars {
                    out.extend(c.to_lowercase());
                }
            }
            Ok(Value::str(out))
        }
        "center" => {
            arity(rt, "str.center", &args, 0, 2)?;
            let width = match args.first() {
                Some(v) => want_int(rt, v, "width")?,
                None => 0,
            };
            let len = s.chars().count() as i64;
            if width <= len {
                return Ok(Value::str(&**s));
            }
            let fill = match args.get(1) {
                Some(v) => {
                    let f = want_str(rt, v, "fill character")?;
                    let mut chars = f.chars();
                    let first = chars
                        .next()
                        .ok_or_else(|| rt.fail("str.center() fill must be one character"))?;
                    if chars.next().is_some() {
                        return Err(rt.fail("str.center() fill must be one character"));
                    }
                    first
                }
                None => ' ',
            };
            let pad = (width - len) as usize;
            let left = pad / 2;
            let right = pad - left;
            let mut out = String::with_capacity(s.len() + pad);
            for _ in 0..left {
                out.push(fill);
            }
            out.push_str(s);
            for _ in 0..right {
                out.push(fill);
            }
            Ok(Value::str(out))
        }
        "swapcase" => {
            exact(rt, "str.swapcase", &args, 0)?;
            let mut out = String::with_capacity(s.len());
            for c in s.chars() {
                if c.is_uppercase() {
                    out.extend(c.to_lowercase());
                } else if c.is_lowercase() {
                    out.extend(c.to_uppercase());
                } else {
                    out.push(c);
                }
            }
            Ok(Value::str(out))
        }
        "title" => {
            exact(rt, "str.title", &args, 0)?;
            let mut out = String::with_capacity(s.len());
            let mut start_word = true;
            for c in s.chars() {
                if c.is_alphabetic() {
                    if start_word {
                        out.extend(c.to_uppercase());
                    } else {
                        out.extend(c.to_lowercase());
                    }
                    start_word = false;
                } else {
                    out.push(c);
                    start_word = true;
                }
            }
            Ok(Value::str(out))
        }
        "zfill" => {
            exact(rt, "str.zfill", &args, 1)?;
            let width = want_int(rt, &args[0], "width")?;
            let len = s.chars().count() as i64;
            if width <= len {
                return Ok(Value::str(&**s));
            }
            let zeros = (width - len) as usize;
            let mut out = String::with_capacity(s.len() + zeros);
            let body = if let Some(rest) = s.strip_prefix('+') {
                out.push('+');
                rest
            } else if let Some(rest) = s.strip_prefix('-') {
                out.push('-');
                rest
            } else {
                &**s
            };
            for _ in 0..zeros {
                out.push('0');
            }
            out.push_str(body);
            Ok(Value::str(out))
        }
        _ => unreachable!(),
    })())
}

fn char_index_of(s: &str, sub: &str) -> i64 {
    match s.find(sub) {
        Some(byte_idx) => s[..byte_idx].chars().count() as i64,
        None => -1,
    }
}

fn str_slice(rt: &Runtime, chars: &[char], args: &[Value], name: &str) -> ExecResult<Value> {
    arity(rt, name, args, 1, 2)?;
    let n = chars.len() as i64;
    let norm = |v: i64| -> usize {
        let x = if v < 0 { v + n } else { v };
        x.clamp(0, n) as usize
    };
    let s = norm(want_int(rt, &args[0], "slice start")?);
    let e = if args.len() == 2 {
        norm(want_int(rt, &args[1], "slice end")?)
    } else {
        chars.len()
    };
    let out: String = if s < e {
        chars[s..e].iter().collect()
    } else {
        String::new()
    };
    Ok(Value::str(out))
}
