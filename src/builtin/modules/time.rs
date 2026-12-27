use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::rc::Rc;
use super::super::helpers::{exact, nf, arity, want_str};
use std::time::{Duration, SystemTime, UNIX_EPOCH, Instant};
use std::fmt::Write as _;
use std::sync::OnceLock;

const WEEKDAYS_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const WEEKDAYS_LONG: [&str; 7] = [
    "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
];
const MONTHS_LONG: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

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
    m.set("localtime", nf("time.localtime", time_localtime));
    m.set("asctime", nf("time.asctime", time_asctime));
    m.set("ctime", nf("time.ctime", time_ctime));
    m.set("strftime", nf("time.strftime", time_strftime));
    m.set("perf_counter", nf("time.perf_counter", time_perf_counter));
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

#[cfg(unix)]
fn local_parts(secs: i64) -> Option<TimeParts> {
    use std::ffi::CStr;
    use std::os::raw::{c_char, c_int, c_long};

    #[repr(C)]
    struct Tm {
        tm_sec: c_int,
        tm_min: c_int,
        tm_hour: c_int,
        tm_mday: c_int,
        tm_mon: c_int,
        tm_year: c_int,
        tm_wday: c_int,
        tm_yday: c_int,
        tm_isdst: c_int,
        tm_gmtoff: c_long,
        tm_zone: *const c_char,
    }

    extern "C" {
        fn localtime_r(timep: *const c_long, result: *mut Tm) -> *mut Tm;
    }

    let t = secs as c_long;
    let mut tm: Tm = unsafe { std::mem::zeroed() };
    let result = unsafe { localtime_r(&t, &mut tm) };
    if result.is_null() {
        return None;
    }
    let raw_wday = tm.tm_wday.clamp(0, 6);
    let weekday = if raw_wday == 0 { 6 } else { (raw_wday - 1) as u32 };
    let zone = if tm.tm_zone.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(tm.tm_zone) }
            .to_str()
            .ok()
            .map(|s| s.to_string())
    };
    Some(TimeParts {
        year: tm.tm_year as i64 + 1900,
        month: (tm.tm_mon + 1).clamp(1, 12) as u32,
        day: tm.tm_mday.clamp(1, 31) as u32,
        hour: tm.tm_hour.clamp(0, 23) as u32,
        minute: tm.tm_min.clamp(0, 59) as u32,
        second: tm.tm_sec.clamp(0, 60) as u32,
        weekday,
        yearday: (tm.tm_yday + 1).clamp(1, 366) as u32,
        isdst: tm.tm_isdst > 0,
        utc_offset: tm.tm_gmtoff as i64,
        zone,
    })
}

#[cfg(windows)]
fn local_parts(secs: i64) -> Option<TimeParts> {
    #[repr(C)]
    struct Tm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
    }

    extern "system" {
        fn _localtime64_s(tm: *mut Tm, time: *const i64) -> i32;
    }

    let mut tm: Tm = unsafe { std::mem::zeroed() };
    let rc = unsafe { _localtime64_s(&mut tm, &secs) };
    if rc != 0 {
        return None;
    }
    let raw_wday = tm.tm_wday.clamp(0, 6);
    let weekday = if raw_wday == 0 { 6 } else { (raw_wday - 1) as u32 };
    let parts = TimeParts {
        year: tm.tm_year as i64 + 1900,
        month: (tm.tm_mon + 1).clamp(1, 12) as u32,
        day: tm.tm_mday.clamp(1, 31) as u32,
        hour: tm.tm_hour.clamp(0, 23) as u32,
        minute: tm.tm_min.clamp(0, 59) as u32,
        second: tm.tm_sec.clamp(0, 60) as u32,
        weekday,
        yearday: (tm.tm_yday + 1).clamp(1, 366) as u32,
        isdst: tm.tm_isdst > 0,
        utc_offset: 0,
        zone: None,
    };
    let offset = epoch_from_parts(&parts) - secs;
    Some(TimeParts { utc_offset: offset, ..parts })
}

#[cfg(windows)]
fn epoch_from_parts(p: &TimeParts) -> i64 {
    let y = if p.month <= 2 { p.year - 1 } else { p.year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if p.month > 2 { p.month as i64 - 3 } else { p.month as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + p.day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    days * 86_400 + p.hour as i64 * 3600 + p.minute as i64 * 60 + p.second as i64
}

#[cfg(not(any(unix, windows)))]
fn local_parts(_secs: i64) -> Option<TimeParts> {
    None
}

fn local_time(secs: i64) -> TimeParts {
    local_parts(secs).unwrap_or_else(|| parts_from_epoch(secs, 0, false, Some("UTC".to_string())))
}

fn time_localtime(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "time.localtime", &args, 0, 1)?;
    let secs = match args.first() {
        Some(v) => epoch_arg(rt, v, "time.localtime")?,
        None => now_secs(rt, "time.localtime")?,
    };
    Ok(parts_to_value(&local_time(secs)))
}

fn format_asctime(p: &TimeParts) -> String {
    format!(
        "{} {} {:2} {:02}:{:02}:{:02} {}",
        WEEKDAYS_SHORT[((p.weekday + 1) % 7) as usize],
        MONTHS_SHORT[(p.month - 1) as usize],
        p.day,
        p.hour,
        p.minute,
        p.second,
        p.year
    )
}

fn int_from_value(rt: &Runtime, v: &Value, what: &str, field: &str) -> ExecResult<i64> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Big(b) => b
            .to_i64()
            .ok_or_else(|| rt.fail(format!("{}: field '{}' is too large", what, field))),
        Value::Float(f) if f.is_finite() => Ok(f.trunc() as i64),
        other => Err(rt.fail(format!(
            "{}: field '{}' must be an integer, got '{}'",
            what,
            field,
            other.type_name()
        ))),
    }
}

fn read_field(rt: &Runtime, dict: &Dict, key: &str, what: &str) -> ExecResult<i64> {
    match dict.get_str(key) {
        Some(v) => int_from_value(rt, &v, what, key),
        None => Err(rt.fail(format!(
            "{} expects a time dictionary (missing field '{}')",
            what, key
        ))),
    }
}

fn time_from_value(rt: &Runtime, v: &Value, what: &str) -> ExecResult<TimeParts> {
    let Value::Dict(map) = v else {
        return Err(rt.fail(format!(
            "{} expects a time dictionary from time.gmtime() or time.localtime(), got '{}'",
            what,
            v.type_name()
        )));
    };
    let map = map.borrow();
    let year = read_field(rt, &map, "year", what)?;
    let month = read_field(rt, &map, "month", what)?;
    let day = read_field(rt, &map, "day", what)?;
    let hour = read_field(rt, &map, "hour", what)?;
    let minute = read_field(rt, &map, "minute", what)?;
    let second = read_field(rt, &map, "second", what)?;
    let weekday = read_field(rt, &map, "weekday", what)?;
    let yearday = read_field(rt, &map, "yearday", what)?;
    if !(1..=12).contains(&month) {
        return Err(rt.fail(format!("{}: month {} is out of range 1..12", what, month)));
    }
    if !(1..=31).contains(&day) {
        return Err(rt.fail(format!("{}: day {} is out of range 1..31", what, day)));
    }
    if !(0..=23).contains(&hour) {
        return Err(rt.fail(format!("{}: hour {} is out of range 0..23", what, hour)));
    }
    if !(0..=59).contains(&minute) {
        return Err(rt.fail(format!("{}: minute {} is out of range 0..59", what, minute)));
    }
    if !(0..=60).contains(&second) {
        return Err(rt.fail(format!("{}: second {} is out of range 0..60", what, second)));
    }
    if !(0..=6).contains(&weekday) {
        return Err(rt.fail(format!("{}: weekday {} is out of range 0..6", what, weekday)));
    }
    if !(1..=366).contains(&yearday) {
        return Err(rt.fail(format!("{}: yearday {} is out of range 1..366", what, yearday)));
    }
    let isdst = match map.get_str("isdst") {
        Some(Value::Bool(b)) => b,
        Some(Value::Int(i)) => i != 0,
        Some(Value::Null) | None => false,
        Some(other) => {
            return Err(rt.fail(format!(
                "{}: field 'isdst' must be a bool, got '{}'",
                what,
                other.type_name()
            )))
        }
    };
    let utc_offset = match map.get_str("gmtoff") {
        Some(Value::Null) | None => 0,
        Some(v) => int_from_value(rt, &v, what, "gmtoff")?,
    };
    let zone = match map.get_str("zone") {
        Some(Value::Str(s)) => Some(s.to_string()),
        _ => None,
    };
    Ok(TimeParts {
        year,
        month: month as u32,
        day: day as u32,
        hour: hour as u32,
        minute: minute as u32,
        second: second as u32,
        weekday: weekday as u32,
        yearday: yearday as u32,
        isdst,
        utc_offset,
        zone,
    })
}

fn time_asctime(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "time.asctime", &args, 0, 1)?;
    let parts = match args.first() {
        Some(v) => time_from_value(rt, v, "time.asctime")?,
        None => local_time(now_secs(rt, "time.asctime")?),
    };
    Ok(Value::str(format_asctime(&parts)))
}

fn time_ctime(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "time.ctime", &args, 0, 1)?;
    let secs = match args.first() {
        Some(v) => epoch_arg(rt, v, "time.ctime")?,
        None => now_secs(rt, "time.ctime")?,
    };
    Ok(Value::str(format_asctime(&local_time(secs))))
}

fn format_strftime(fmt: &str, p: &TimeParts) -> String {
    let mut out = String::with_capacity(fmt.len() + 16);
    let mut chars = fmt.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(d) = chars.next() else {
            out.push('%');
            break;
        };
        match d {
            '%' => out.push('%'),
            'Y' => {
                if (0..10_000).contains(&p.year) {
                    let _ = write!(out, "{:04}", p.year);
                } else {
                    let _ = write!(out, "{}", p.year);
                }
            }
            'y' => {
                let _ = write!(out, "{:02}", p.year.rem_euclid(100));
            }
            'm' => {
                let _ = write!(out, "{:02}", p.month);
            }
            'd' => {
                let _ = write!(out, "{:02}", p.day);
            }
            'e' => {
                let _ = write!(out, "{:2}", p.day);
            }
            'H' => {
                let _ = write!(out, "{:02}", p.hour);
            }
            'I' => {
                let h = match p.hour % 12 {
                    0 => 12,
                    other => other,
                };
                let _ = write!(out, "{:02}", h);
            }
            'M' => {
                let _ = write!(out, "{:02}", p.minute);
            }
            'S' => {
                let _ = write!(out, "{:02}", p.second);
            }
            'p' => out.push_str(if p.hour < 12 { "AM" } else { "PM" }),
            'a' => out.push_str(WEEKDAYS_SHORT[((p.weekday + 1) % 7) as usize]),
            'A' => out.push_str(WEEKDAYS_LONG[((p.weekday + 1) % 7) as usize]),
            'b' | 'h' => out.push_str(MONTHS_SHORT[(p.month - 1) as usize]),
            'B' => out.push_str(MONTHS_LONG[(p.month - 1) as usize]),
            'j' => {
                let _ = write!(out, "{:03}", p.yearday);
            }
            'w' => {
                let _ = write!(out, "{}", (p.weekday + 1) % 7);
            }
            'u' => {
                let _ = write!(out, "{}", p.weekday + 1);
            }
            'z' => {
                let sign = if p.utc_offset < 0 { '-' } else { '+' };
                let abs = p.utc_offset.abs();
                let _ = write!(out, "{}{:02}{:02}", sign, abs / 3600, (abs % 3600) / 60);
            }
            'Z' => {
                if let Some(zone) = &p.zone {
                    out.push_str(zone);
                } else if p.utc_offset == 0 {
                    out.push_str("UTC");
                }
            }
            'c' => out.push_str(&format_asctime(p)),
            'F' => {
                let _ = write!(out, "{:04}-{:02}-{:02}", p.year, p.month, p.day);
            }
            'T' => {
                let _ = write!(out, "{:02}:{:02}:{:02}", p.hour, p.minute, p.second);
            }
            'R' => {
                let _ = write!(out, "{:02}:{:02}", p.hour, p.minute);
            }
            'D' | 'x' => {
                let _ = write!(out, "{:02}/{:02}/{:02}", p.month, p.day, p.year.rem_euclid(100));
            }
            'X' => {
                let _ = write!(out, "{:02}:{:02}:{:02}", p.hour, p.minute, p.second);
            }
            'r' => {
                let h = match p.hour % 12 {
                    0 => 12,
                    other => other,
                };
                let _ = write!(
                    out,
                    "{:02}:{:02}:{:02} {}",
                    h,
                    p.minute,
                    p.second,
                    if p.hour < 12 { "AM" } else { "PM" }
                );
            }
            't' => out.push('\t'),
            'n' => out.push('\n'),
            other => {
                out.push('%');
                out.push(other);
            }
        }
    }
    out
}

fn time_strftime(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "time.strftime", &args, 1, 2)?;
    let fmt = want_str(rt, &args[0], "format")?;
    let parts = match args.get(1) {
        Some(v) => time_from_value(rt, v, "time.strftime")?,
        None => local_time(now_secs(rt, "time.strftime")?),
    };
    Ok(Value::str(format_strftime(&fmt, &parts)))
}

fn perf_counter_seconds() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = START.get_or_init(Instant::now);
    start.elapsed().as_secs_f64()
}

fn time_perf_counter(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "time.perf_counter", &args, 0)?;
    Ok(Value::Float(perf_counter_seconds()))
}