use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use super::super::helpers::{exact, nf, arity};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
struct TimeParts {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    weekday: u32,
    yearday: u32,
    isdst: bool,
    utc_offset: i64,
    zone: Option<String>,
}

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("time");
    m.set("now", nf("time.now", time_now));
    m.set("sleep", nf("time.sleep", time_sleep));
    m.set("gmtime", nf("time.gmtime", time_gmtime));

    m
}

fn time_now(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "time.now", &args, 0)?;
    let d = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| rt.fail(format!("time.now: {}", e)))?;
    Ok(Value::Float(d.as_secs_f64()))
}

fn time_sleep(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "time.sleep", &args, 1)?;
    let secs = match args[0] {
        Value::Float(f) => f,
        Value::Int(i) => i as f64,
        Value::Big(ref b) => b.to_f64(),
        ref other => {
            return Err(rt.fail(format!(
                "time.sleep: seconds must be a number, got '{}'",
                other.type_name()
            )))
        }
    };
    if !secs.is_finite() || secs < 0.0 {
        return Err(rt.fail("time.sleep() needs a finite, non-negative number of seconds"));
    }
    std::thread::sleep(Duration::from_secs_f64(secs.min(86400.0 * 365.0)));
    Ok(Value::Null)
}

fn parts_to_value(p: &TimeParts) -> Value {
    let mut d = Dict::new();
    d.insert(Key::Str(Rc::from("year")), Value::Int(p.year));
    d.insert(Key::Str(Rc::from("month")), Value::Int(p.month as i64));
    d.insert(Key::Str(Rc::from("day")), Value::Int(p.day as i64));
    d.insert(Key::Str(Rc::from("hour")), Value::Int(p.hour as i64));
    d.insert(Key::Str(Rc::from("minute")), Value::Int(p.minute as i64));
    d.insert(Key::Str(Rc::from("second")), Value::Int(p.second as i64));
    d.insert(Key::Str(Rc::from("weekday")), Value::Int(p.weekday as i64));
    d.insert(Key::Str(Rc::from("yearday")), Value::Int(p.yearday as i64));
    d.insert(Key::Str(Rc::from("isdst")), Value::Bool(p.isdst));
    d.insert(Key::Str(Rc::from("gmtoff")), Value::Int(p.utc_offset));
    d.insert(
        Key::Str(Rc::from("zone")),
        match &p.zone {
            Some(z) => Value::str(z),
            None => Value::Null,
        },
    );
    Value::dict(d)
}

fn parts_from_epoch(epoch: i64, utc_offset: i64, isdst: bool, zone: Option<String>) -> TimeParts {
    const SECS_PER_DAY: i64 = 86_400;
    let days = epoch.div_euclid(SECS_PER_DAY);
    let rem = epoch.rem_euclid(SECS_PER_DAY);
    let hour = (rem / 3600) as u32;
    let minute = ((rem % 3600) / 60) as u32;
    let second = (rem % 60) as u32;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = y + if month <= 2 { 1 } else { 0 };

    let weekday = (days + 3).rem_euclid(7) as u32; // 1970-01-01 was a thursday
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    const CUMULATIVE: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let yearday = CUMULATIVE[(month - 1) as usize] + if leap && month > 2 { 1 } else { 0 } + day;

    TimeParts {
        year,
        month,
        day,
        hour,
        minute,
        second,
        weekday,
        yearday,
        isdst,
        utc_offset,
        zone,
    }
}

fn now_secs(rt: &Runtime, what: &str) -> ExecResult<i64> {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| rt.fail(format!("{}: {}", what, e)))?;
    Ok(d.as_secs() as i64)
}

fn epoch_arg(rt: &Runtime, v: &Value, what: &str) -> ExecResult<i64> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Big(b) => b
            .to_i64()
            .ok_or_else(|| rt.fail(format!("{}: timestamp is too large", what))),
        Value::Float(f) => {
            if !f.is_finite() {
                return Err(rt.fail(format!("{}: timestamp must be finite", what)));
            }
            const MIN: f64 = -9_223_372_036_854_775_808.0;
            const MAX_EXCL: f64 = 9_223_372_036_854_775_808.0;
            let t = f.trunc();
            if t < MIN || t >= MAX_EXCL {
                return Err(rt.fail(format!("{}: timestamp is out of range", what)));
            }
            Ok(t as i64)
        }
        Value::Bool(b) => Ok(*b as i64),
        other => Err(rt.fail(format!(
            "{}: timestamp must be a number, got '{}'",
            what,
            other.type_name()
        ))),
    }
}

fn utc_time(secs: i64) -> TimeParts {
    parts_from_epoch(secs, 0, false, Some("UTC".to_string()))
}

fn time_gmtime(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "time.gmtime", &args, 0, 1)?;
    let secs = match args.first() {
        Some(v) => epoch_arg(rt, v, "time.gmtime")?,
        None => now_secs(rt, "time.gmtime")?,
    };
    Ok(parts_to_value(&utc_time(secs)))
}