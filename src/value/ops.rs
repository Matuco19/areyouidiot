use super::dict::key_from_value;
use super::model::Value;
use crate::bigint::BigInt;
use std::cmp::Ordering;
use std::rc::Rc;

fn is_number(v: &Value) -> bool {
    matches!(
        v,
        Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::Big(_)
    )
}

fn big_float_cmp(big: &BigInt, f: f64) -> Option<Ordering> {
    if f.is_nan() {
        return None;
    }
    if f == f64::INFINITY {
        return Some(Ordering::Less);
    }
    if f == f64::NEG_INFINITY {
        return Some(Ordering::Greater);
    }
    let t = f.trunc();
    let text = format!("{:.0}", t);
    let t_big = BigInt::parse_dec(&text)?;
    match BigInt::cmp(big, &t_big) {
        Ordering::Equal => {
            if f > t {
                Some(Ordering::Less)
            } else if f < t {
                Some(Ordering::Greater)
            } else {
                Some(Ordering::Equal)
            }
        }
        other => Some(other),
    }
}

fn numeric_cmp(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Bool(x), Value::Bool(y)) => Some((*x as i64).cmp(&(*y as i64))),
        (Value::Bool(x), other) => numeric_cmp(&Value::Int(*x as i64), other),
        (other, Value::Bool(y)) => numeric_cmp(other, &Value::Int(*y as i64)),
        (Value::Int(x), Value::Int(y)) => Some(x.cmp(y)),
        (Value::Big(x), Value::Big(y)) => Some(BigInt::cmp(x, y)),
        (Value::Int(x), Value::Big(y)) => Some(BigInt::cmp(&BigInt::from_i64(*x), y)),
        (Value::Big(x), Value::Int(y)) => Some(BigInt::cmp(x, &BigInt::from_i64(*y))),
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y),
        (Value::Int(x), Value::Float(y)) => big_float_cmp(&BigInt::from_i64(*x), *y),
        (Value::Float(x), Value::Int(y)) => {
            big_float_cmp(&BigInt::from_i64(*y), *x).map(Ordering::reverse)
        }
        (Value::Big(x), Value::Float(y)) => big_float_cmp(x, *y),
        (Value::Float(x), Value::Big(y)) => big_float_cmp(y, *x).map(Ordering::reverse),
        _ => None,
    }
}

fn eq_depth(a: &Value, b: &Value, depth: usize) -> bool {
    if depth > 128 {
        return match (a, b) {
            (Value::Array(x), Value::Array(y)) => Rc::ptr_eq(x, y),
            (Value::Dict(x), Value::Dict(y)) => Rc::ptr_eq(x, y),
            _ => true,
        };
    }
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Bool(x), Value::Int(_) | Value::Float(_) | Value::Big(_)) => {
            numeric_cmp(&Value::Int(*x as i64), b) == Some(Ordering::Equal)
        }
        (Value::Int(_) | Value::Float(_) | Value::Big(_), Value::Bool(y)) => {
            numeric_cmp(a, &Value::Int(*y as i64)) == Some(Ordering::Equal)
        }
        (Value::Int(_), Value::Int(_))
        | (Value::Float(_), Value::Float(_))
        | (Value::Big(_), Value::Big(_))
        | (Value::Int(_), Value::Float(_))
        | (Value::Float(_), Value::Int(_))
        | (Value::Int(_), Value::Big(_))
        | (Value::Big(_), Value::Int(_))
        | (Value::Float(_), Value::Big(_))
        | (Value::Big(_), Value::Float(_)) => numeric_cmp(a, b) == Some(Ordering::Equal),
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Array(x), Value::Array(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let xb = x.borrow();
            let yb = y.borrow();
            xb.len() == yb.len()
                && xb
                    .iter()
                    .zip(yb.iter())
                    .all(|(p, q)| eq_depth(p, q, depth + 1))
        }
        (Value::Dict(x), Value::Dict(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let xb = x.borrow();
            let yb = y.borrow();
            xb.len() == yb.len()
                && xb.iter().all(|(k, v)| match yb.get(k) {
                    Some(w) => eq_depth(v, w, depth + 1),
                    None => false,
                })
        }
        (Value::Instance(x), Value::Instance(y)) => Rc::ptr_eq(x, y),
        (Value::Class(x), Value::Class(y)) => Rc::ptr_eq(x, y),
        (Value::Function(x), Value::Function(y)) => Rc::ptr_eq(x, y),
        (Value::Module(x), Value::Module(y)) => Rc::ptr_eq(x, y),
        (Value::Partial(x), Value::Partial(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

pub fn values_equal(a: &Value, b: &Value) -> bool {
    eq_depth(a, b, 0)
}

pub fn compare_values(a: &Value, b: &Value) -> Result<Ordering, String> {
    if is_number(a) && is_number(b) {
        return numeric_cmp(a, b).ok_or_else(|| "cannot order NaN".to_string());
    }
    match (a, b) {
        (Value::Str(x), Value::Str(y)) => Ok(x.cmp(y)),
        (Value::Null, Value::Null) => Ok(Ordering::Equal),
        (Value::Array(x), Value::Array(y)) => {
            let xb = x.borrow();
            let yb = y.borrow();
            for (p, q) in xb.iter().zip(yb.iter()) {
                let c = compare_values(p, q)?;
                if c != Ordering::Equal {
                    return Ok(c);
                }
            }
            Ok(xb.len().cmp(&yb.len()))
        }
        _ => Err(format!(
            "cannot compare '{}' with '{}'",
            a.type_name(),
            b.type_name()
        )),
    }
}

pub fn contains_value(container: &Value, needle: &Value) -> Result<bool, String> {
    match container {
        Value::Str(s) => match needle {
            Value::Str(sub) => Ok(s.contains(&**sub)),
            other => Err(format!(
                "'in <str>' expects a string on the left, got '{}'",
                other.type_name()
            )),
        },
        Value::Array(a) => Ok(a.borrow().iter().any(|v| values_equal(v, needle))),
        Value::Dict(d) => {
            let key = key_from_value(needle)?;
            Ok(d.borrow().contains_key(&key))
        }
        other => Err(format!("'in' is not supported for '{}'", other.type_name())),
    }
}
