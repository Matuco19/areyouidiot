use super::super::helpers::{arity, exact, nf, want_int, want_str};
use crate::regex::Regex;
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

const MAX_CACHE_ENTRIES: usize = 512;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("regex");
    m.set("match", nf("regex.match", regex_match));
    m.set("groups", nf("regex.groups", regex_groups));
    m.set("replace", nf("regex.replace", regex_replace));
    m.set("find", nf("regex.find", regex_find));
    m.set("findAll", nf("regex.findAll", regex_find_all));
    m.set("fullMatch", nf("regex.fullMatch", regex_full_match));
    m.set("split", nf("regex.split", regex_split));
    m
}

fn cached_regex(rt: &mut Runtime, pattern: &str, full: bool) -> ExecResult<Rc<Regex>> {
    let key = if full {
        format!("f\u{0}{}", pattern)
    } else {
        pattern.to_string()
    };
    if let Some(re) = rt.regex_cache.get(&key) {
        return Ok(re.clone());
    }
    let compiled = if full {
        Regex::compile_full(pattern)
    } else {
        Regex::compile(pattern)
    }
    .map_err(|e| rt.fail(format!("regex: {}", e)))?;
    let rc = Rc::new(compiled);
    if rt.regex_cache.len() >= MAX_CACHE_ENTRIES {
        rt.regex_cache.clear();
    }
    rt.regex_cache.insert(key, rc.clone());
    Ok(rc)
}

fn regex_match(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.match", &args, 2)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let re = cached_regex(rt, &pattern, false)?;
    Ok(Value::Bool(re.match_from_start(&text).is_some()))
}

fn regex_groups(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.groups", &args, 2)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let re = cached_regex(rt, &pattern, false)?;
    let Some(m) = re.search(&text) else {
        return Ok(Value::Null);
    };
    let mut out = Vec::with_capacity(m.group_count() + 1);
    for i in 0..=m.group_count() {
        out.push(match m.group(&text, i) {
            Some(s) => Value::str(s),
            None => Value::Null,
        });
    }
    Ok(Value::array(out))
}

fn expand_replacement(replacement: &str, text: &str, m: &crate::regex::Match, out: &mut String) {
    let chars: Vec<char> = replacement.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c != '$' {
            out.push(c);
            i += 1;
            continue;
        }
        i += 1;
        match chars.get(i).copied() {
            None => out.push('$'),
            Some('$') => {
                out.push('$');
                i += 1;
            }
            Some('{') => {
                i += 1;
                let start = i;
                while i < chars.len() && chars[i] != '}' {
                    i += 1;
                }
                if i < chars.len() && chars[i] == '}' {
                    let digits: String = chars[start..i].iter().collect();
                    i += 1;
                    if let Ok(index) = digits.parse::<usize>() {
                        if let Some(s) = m.group(text, index) {
                            out.push_str(s);
                        }
                    } else {
                        out.push('$');
                        out.push('{');
                        out.push_str(&digits);
                        out.push('}');
                    }
                } else {
                    out.push('$');
                    out.push('{');
                    out.push_str(&chars[start..].iter().collect::<String>());
                    break;
                }
            }
            Some(d) if d.is_ascii_digit() => {
                let mut index = 0usize;
                while i < chars.len() {
                    if let Some(v) = chars[i].to_digit(10) {
                        index = index * 10 + v as usize;
                        i += 1;
                    } else {
                        break;
                    }
                }
                if let Some(s) = m.group(text, index) {
                    out.push_str(s);
                }
            }
            Some(other) => {
                out.push('$');
                out.push(other);
                i += 1;
            }
        }
    }
}

fn regex_replace(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.replace", &args, 3)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let replacement = want_str(rt, &args[2], "replacement")?;
    let re = cached_regex(rt, &pattern, false)?;
    let matches = re.find_all(&text);
    if matches.is_empty() {
        return Ok(Value::str(&*text));
    }
    let mut out = String::with_capacity(text.len());
    let mut last = 0usize;
    for m in &matches {
        out.push_str(&text[last..m.start()]);
        expand_replacement(&replacement, &text, m, &mut out);
        last = m.end();
    }
    out.push_str(&text[last..]);
    Ok(Value::str(out))
}

fn regex_find(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "regex.find", &args, 2, 3)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let group = match args.get(2) {
        Some(v) => {
            let g = want_int(rt, v, "group index")?;
            if g < 0 {
                return Err(rt.fail("regex.find() group index cannot be negative"));
            }
            g as usize
        }
        None => 0,
    };
    let re = cached_regex(rt, &pattern, false)?;
    let Some(m) = re.search(&text) else {
        return Ok(Value::Null);
    };
    if group > m.group_count() {
        return Err(rt.fail(format!(
            "regex.find() group {} does not exist (pattern has {} capture group(s))",
            group,
            m.group_count()
        )));
    }
    Ok(match m.group(&text, group) {
        Some(s) => Value::str(s),
        None => Value::Null,
    })
}

fn regex_find_all(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.findAll", &args, 2)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let re = cached_regex(rt, &pattern, false)?;
    let matches = re.find_all(&text);
    let mut out = Vec::with_capacity(matches.len());
    for m in &matches {
        out.push(Value::str(m.text(&text)));
    }
    Ok(Value::array(out))
}

fn regex_full_match(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.fullMatch", &args, 2)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let re = cached_regex(rt, &pattern, true)?;
    Ok(Value::Bool(re.match_from_start(&text).is_some()))
}

fn regex_split(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "regex.split", &args, 2)?;
    let pattern = want_str(rt, &args[0], "pattern")?;
    let text = want_str(rt, &args[1], "text")?;
    let re = cached_regex(rt, &pattern, false)?;
    let matches = re.find_all(&text);
    if matches.is_empty() {
        return Ok(Value::array(vec![Value::str(&*text)]));
    }
    let mut parts = Vec::with_capacity(matches.len() + 1);
    let mut last = 0usize;
    for m in &matches {
        parts.push(Value::str(&text[last..m.start()]));
        last = m.end();
    }
    parts.push(Value::str(&text[last..]));
    Ok(Value::array(parts))
}
