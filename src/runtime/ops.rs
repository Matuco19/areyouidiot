use super::{ExecResult, Runtime};
use crate::ast::{BinOp, UnOp};
use crate::bigint::BigInt;
use crate::value::*;
use std::cell::RefCell;
use std::rc::Rc;

impl Runtime {
    pub(super) fn apply_unop(&self, op: UnOp, v: Value, line: usize) -> ExecResult<Value> {
        match op {
            UnOp::Not => Ok(Value::Bool(!v.truthy())),
            UnOp::Pos => match v {
                Value::Int(_) | Value::Float(_) | Value::Big(_) => Ok(v),
                other => Err(self.fail_at(line, format!("bad operand type for unary '+': '{}'", other.type_name()))),
            },
            UnOp::Neg => match v {
                Value::Int(i) => match i.checked_neg() {
                    Some(n) => Ok(Value::Int(n)),
                    None => Ok(Value::Big(Rc::new(BigInt::from_i64(i).negated()))),
                },
                Value::Float(f) => Ok(Value::Float(-f)),
                Value::Big(b) => Ok(Value::Big(Rc::new(b.negated()))),
                other => Err(self.fail_at(line, format!("bad operand type for unary '-': '{}'", other.type_name()))),
            },
            UnOp::BitNot => match v {
                Value::Int(i) => Ok(Value::Int(!i)),
                other => Err(self.fail_at(line, format!("bad operand type for '~': '{}'", other.type_name()))),
            },
        }
    }

    pub(super) fn int_repeat_count(v: &Value) -> Option<i64> {
        match v {
            Value::Int(i) => Some(*i),
            Value::Big(b) => b.to_i64(),
            _ => None,
        }
    }

    pub(super) fn repeat_string(&self, s: &str, n: i64, line: usize) -> ExecResult<Value> {
        if n <= 0 || s.is_empty() {
            return Ok(Value::str(""));
        }
        let total = (s.len() as u128).saturating_mul(n as u128);
        if total > 64 * 1024 * 1024 {
            return Err(self.fail_at(line, "string repetition is too large (limit 64 MiB)"));
        }
        Ok(Value::str(s.repeat(n as usize)))
    }

    pub(super) fn repeat_array(&self, a: &Rc<RefCell<Vec<Value>>>, count: i64, line: usize) -> ExecResult<Value> {
        let base = a.borrow();
        if count <= 0 || base.is_empty() {
            return Ok(Value::array(Vec::new()));
        }
        if (base.len() as u128).saturating_mul(count as u128) > 10_000_000 {
            return Err(self.fail_at(line, "array repetition is too large (limit 10,000,000 items)"));
        }
        let mut out = Vec::with_capacity(base.len() * count as usize);
        for _ in 0..count {
            out.extend(base.iter().cloned());
        }
        Ok(Value::array(out))
    }

    pub(super) fn numeric_binop(&self, op: BinOp, l: Value, r: Value, line: usize) -> ExecResult<Value> {
        let bad = |a: &Value, b: &Value, symbol: &str| {
            self.fail_at(
                line,
                format!("unsupported operand types for {}: '{}' and '{}'", symbol, a.type_name(), b.type_name()),
            )
        };
        let sym = match op {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::FloorDiv => "//",
            BinOp::Mod => "%",
            BinOp::Pow => "**",
            _ => "?",
        };
        let is_num = |v: &Value| matches!(v, Value::Int(_) | Value::Float(_) | Value::Big(_));
        if !is_num(&l) || !is_num(&r) {
            return Err(bad(&l, &r, sym));
        }

        if matches!(l, Value::Float(_)) || matches!(r, Value::Float(_)) {
            let a = l.as_f64().unwrap_or(f64::NAN);
            let b = r.as_f64().unwrap_or(f64::NAN);
            let out = match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => {
                    if b == 0.0 {
                        return Err(self.fail_at(line, "division by zero"));
                    }
                    a / b
                }
                BinOp::FloorDiv => {
                    if b == 0.0 {
                        return Err(self.fail_at(line, "division by zero"));
                    }
                    (a / b).floor()
                }
                BinOp::Mod => {
                    if b == 0.0 {
                        return Err(self.fail_at(line, "division by zero"));
                    }
                    float_mod(a, b)
                }
                BinOp::Pow => a.powf(b),
                _ => unreachable!(),
            };
            return Ok(Value::Float(out));
        }

        if matches!(l, Value::Big(_)) || matches!(r, Value::Big(_)) {
            let to_big = |v: &Value| -> BigInt {
                match v {
                    Value::Big(b) => (**b).clone(),
                    Value::Int(i) => BigInt::from_i64(*i),
                    _ => BigInt::zero(),
                }
            };
            let a = to_big(&l);
            let b = to_big(&r);
            let out = match op {
                BinOp::Add => a.add(&b),
                BinOp::Sub => a.sub(&b),
                BinOp::Mul => a.mul(&b),
                BinOp::Div => {
                    let (q, _) = a.div_mod_trunc(&b).ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    q
                }
                BinOp::FloorDiv => {
                    let (q, _) = a.div_mod_floor(&b).ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    q
                }
                BinOp::Mod => {
                    let (_, rem) = a.div_mod_floor(&b).ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    rem
                }
                BinOp::Pow => {
                    if b.is_neg() {
                        return Ok(Value::Float(a.to_f64().powf(b.to_f64())));
                    }
                    let exp = b.to_i64().ok_or_else(|| self.fail_at(line, "exponent is too large"))?;
                    if exp > 1_000_000 {
                        return Err(self.fail_at(line, "exponent is too large (limit 1,000,000)"));
                    }
                    a.pow(exp as u32)
                }
                _ => unreachable!(),
            };
            return Ok(Value::Big(Rc::new(out)));
        }

        let (a, b) = match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => (*a, *b),
            _ => unreachable!(),
        };
        match op {
            BinOp::Add => match a.checked_add(b) {
                Some(v) => Ok(Value::Int(v)),
                None => Ok(Value::Big(Rc::new(BigInt::from_i64(a).add(&BigInt::from_i64(b))))),
            },
            BinOp::Sub => match a.checked_sub(b) {
                Some(v) => Ok(Value::Int(v)),
                None => Ok(Value::Big(Rc::new(BigInt::from_i64(a).sub(&BigInt::from_i64(b))))),
            },
            BinOp::Mul => match a.checked_mul(b) {
                Some(v) => Ok(Value::Int(v)),
                None => Ok(Value::Big(Rc::new(BigInt::from_i64(a).mul(&BigInt::from_i64(b))))),
            },
            BinOp::Div => {
                if b == 0 {
                    return Err(self.fail_at(line, "division by zero"));
                }
                Ok(Value::Float(a as f64 / b as f64))
            }
            BinOp::FloorDiv => {
                if b == 0 {
                    return Err(self.fail_at(line, "division by zero"));
                }
                if a == i64::MIN && b == -1 {
                    return Ok(Value::Big(Rc::new(BigInt::from_i64(a).div_mod_floor(&BigInt::from_i64(b)).unwrap().0)));
                }
                let mut q = a / b;
                let rem = a % b;
                if rem != 0 && ((rem < 0) != (b < 0)) {
                    q -= 1;
                }
                Ok(Value::Int(q))
            }
            BinOp::Mod => {
                if b == 0 {
                    return Err(self.fail_at(line, "division by zero"));
                }
                let mut rem = a % b;
                if rem != 0 && ((rem < 0) != (b < 0)) {
                    rem += b;
                }
                Ok(Value::Int(rem))
            }
            BinOp::Pow => {
                if b < 0 {
                    if a == 0 {
                        return Err(self.fail_at(line, "0 cannot be raised to a negative power"));
                    }
                    return Ok(Value::Float((a as f64).powf(b as f64)));
                }
                if b > 1_000_000 {
                    return Err(self.fail_at(line, "exponent is too large (limit 1,000,000)"));
                }
                match a.checked_pow(b as u32) {
                    Some(v) => Ok(Value::Int(v)),
                    None => Ok(Value::Big(Rc::new(BigInt::from_i64(a).pow(b as u32)))),
                }
            }
            _ => unreachable!(),
        }
    }
}

fn float_mod(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r != 0.0 && (r < 0.0) != (b < 0.0) {
        r + b
    } else {
        r
    }
}