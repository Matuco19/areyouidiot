use super::super::helpers::{exact, nf, want_str};
use crate::regex::Regex;
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

const MAX_CACHE_ENTRIES: usize = 512;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("regex");
    m.set("match", nf("regex.match", regex_match));
    m.set("groups", nf("regex.groups", regex_groups));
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
