use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use super::super::helpers::{exact, nf, want_float};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("time");
    m.set("now", nf("time.now", time_now));
    m.set("sleep", nf("time.sleep", time_sleep));
    m
}

fn time_now(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "time.now", &args, 0)?;
    let d = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| rt.fail(format!("time.now: {}", e)))?;
    Ok(Value::Float(d.as_secs_f64()))
}

fn time_sleep(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "time.sleep", &args, 1)?;
    let secs = want_float(rt, &args[0], "seconds")?;
    if !secs.is_finite() || secs < 0.0 {
        return Err(rt.fail("time.sleep() needs a finite, non-negative number of seconds"));
    }
    std::thread::sleep(Duration::from_secs_f64(secs.min(86400.0 * 365.0)));
    Ok(Value::Null)
}