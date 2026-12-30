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
                Value::Bool(b) => Ok(Value::Int(b as i64)),
                Value::Int(_) | Value::Float(_) | Value::Big(_) => Ok(v),
                other => Err(self.fail_at(
                    line,
                    format!("bad operand type for unary '+': '{}'", other.type_name()),
                )),
            },
            UnOp::Neg => match v {
                Value::Bool(b) => Ok(Value::Int(-(b as i64))),
                Value::Int(i) => match i.checked_neg() {
                    Some(n) => Ok(Value::Int(n)),
                    None => Ok(Value::Big(Rc::new(BigInt::from_i64(i).negated()))),
                },
                Value::Float(f) => Ok(Value::Float(-f)),
                Value::Big(b) => Ok(Value::Big(Rc::new(b.negated()))),
                other => Err(self.fail_at(
                    line,
                    format!("bad operand type for unary '-': '{}'", other.type_name()),
                )),
            },
            UnOp::BitNot => match v {
                Value::Bool(b) => Ok(Value::Int(!(b as i64))),
                Value::Int(i) => Ok(Value::Int(!i)),
                other => Err(self.fail_at(
                    line,
                    format!("bad operand type for '~': '{}'", other.type_name()),
                )),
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

    pub(super) fn repeat_array(
        &self,
        a: &Rc<RefCell<Vec<Value>>>,
        count: i64,
        line: usize,
    ) -> ExecResult<Value> {
        let base = a.borrow();
        if count <= 0 || base.is_empty() {
            return Ok(Value::array(Vec::new()));
        }
        if (base.len() as u128).saturating_mul(count as u128) > 10_000_000 {
            return Err(self.fail_at(
                line,
                "array repetition is too large (limit 10,000,000 items)",
            ));
        }
        let mut out = Vec::with_capacity(base.len() * count as usize);
        for _ in 0..count {
            out.extend(base.iter().cloned());
        }
        Ok(Value::array(out))
    }

    pub(super) fn numeric_binop(
        &self,
        op: BinOp,
        l: Value,
        r: Value,
        line: usize,
    ) -> ExecResult<Value> {
        let l = match l {
            Value::Bool(b) => Value::Int(b as i64),
            other => other,
        };
        let r = match r {
            Value::Bool(b) => Value::Int(b as i64),
            other => other,
        };
        let bad = |a: &Value, b: &Value, symbol: &str| {
            self.fail_at(
                line,
                format!(
                    "unsupported operand types for {}: '{}' and '{}'",
                    symbol,
                    a.type_name(),
                    b.type_name()
                ),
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
                    let (q, _) = a
                        .div_mod_trunc(&b)
                        .ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    q
                }
                BinOp::FloorDiv => {
                    let (q, _) = a
                        .div_mod_floor(&b)
                        .ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    q
                }
                BinOp::Mod => {
                    let (_, rem) = a
                        .div_mod_floor(&b)
                        .ok_or_else(|| self.fail_at(line, "division by zero"))?;
                    rem
                }
                BinOp::Pow => {
                    if b.is_neg() {
                        return Ok(Value::Float(a.to_f64().powf(b.to_f64())));
                    }
                    let exp = b
                        .to_i64()
                        .ok_or_else(|| self.fail_at(line, "exponent is too large"))?;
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
                None => Ok(Value::Big(Rc::new(
                    BigInt::from_i64(a).add(&BigInt::from_i64(b)),
                ))),
            },
            BinOp::Sub => match a.checked_sub(b) {
                Some(v) => Ok(Value::Int(v)),
                None => Ok(Value::Big(Rc::new(
                    BigInt::from_i64(a).sub(&BigInt::from_i64(b)),
                ))),
            },
            BinOp::Mul => match a.checked_mul(b) {
                Some(v) => Ok(Value::Int(v)),
                None => Ok(Value::Big(Rc::new(
                    BigInt::from_i64(a).mul(&BigInt::from_i64(b)),
                ))),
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
                    return Ok(Value::Big(Rc::new(
                        BigInt::from_i64(a)
                            .div_mod_floor(&BigInt::from_i64(b))
                            .unwrap()
                            .0,
                    )));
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

    pub(super) fn slice_indices(
        &self,
        len: usize,
        start: Option<i64>,
        stop: Option<i64>,
        step: i64,
        line: usize,
    ) -> ExecResult<Vec<usize>> {
        if step == 0 {
            return Err(self.fail_at(line, "slice step cannot be zero"));
        }
        let n = len as i64;

        let mut s = start.unwrap_or(if step > 0 { 0 } else { n - 1 });
        let mut e = stop.unwrap_or(if step > 0 { n } else { -1 });
        if start.is_some() && s < 0 {
            s += n;
        }
        if stop.is_some() && e < 0 {
            e += n;
        }
        let mut out = Vec::new();
        if step > 0 {
            s = s.clamp(0, n);
            e = e.clamp(0, n);
            let mut i = s;
            while i < e {
                out.push(i as usize);
                i += step;
            }
        } else {
            s = s.clamp(-1, n - 1);
            e = e.clamp(-1, n - 1);
            let mut i = s;
            while i > e {
                out.push(i as usize);
                i += step;
            }
        }
        Ok(out)
    }

    pub(super) fn slice_value(
        &self,
        obj: &Value,
        start: Option<Value>,
        stop: Option<Value>,
        step: Option<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        let to_opt_i64 = |v: &Option<Value>| -> ExecResult<Option<i64>> {
            match v {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Int(i)) => Ok(Some(*i)),
                Some(Value::Big(b)) => b
                    .to_i64()
                    .map(Some)
                    .ok_or_else(|| self.fail_at(line, "slice index is too large")),
                Some(other) => Err(self.fail_at(
                    line,
                    format!(
                        "slice indices must be integers or null, got '{}'",
                        other.type_name()
                    ),
                )),
            }
        };
        let s = to_opt_i64(&start)?;
        let e = to_opt_i64(&stop)?;
        let st = to_opt_i64(&step)?.unwrap_or(1);
        match obj {
            Value::Array(a) => {
                let base = a.borrow();
                let idxs = self.slice_indices(base.len(), s, e, st, line)?;
                let out: Vec<Value> = idxs.into_iter().map(|i| base[i].clone()).collect();
                Ok(Value::array(out))
            }
            Value::Str(text) => {
                let chars: Vec<char> = text.chars().collect();
                let idxs = self.slice_indices(chars.len(), s, e, st, line)?;
                let out: String = idxs.into_iter().map(|i| chars[i]).collect();
                Ok(Value::str(out))
            }
            other => Err(self.fail_at(
                line,
                format!("'{}' object does not support slicing", other.type_name()),
            )),
        }
    }

    pub(super) fn apply_bitop(
        &self,
        op: BinOp,
        l: Value,
        r: Value,
        line: usize,
    ) -> ExecResult<Value> {
        let l = match l {
            Value::Bool(b) => Value::Int(b as i64),
            other => other,
        };
        let r = match r {
            Value::Bool(b) => Value::Int(b as i64),
            other => other,
        };
        let (a, b) = match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => (*a, *b),
            _ => {
                return Err(self.fail_at(
                    line,
                    format!(
                        "bitwise operators need two int operands, got '{}' and '{}'",
                        l.type_name(),
                        r.type_name()
                    ),
                ))
            }
        };
        let out = match op {
            BinOp::BitAnd => a & b,
            BinOp::BitOr => a | b,
            BinOp::BitXor => a ^ b,
            BinOp::Shl | BinOp::Shr => {
                if !(0..64).contains(&b) {
                    return Err(self.fail_at(
                        line,
                        format!("shift count {} is out of range (expected 0..63)", b),
                    ));
                }
                if op == BinOp::Shl {
                    a.wrapping_shl(b as u32)
                } else {
                    a.wrapping_shr(b as u32)
                }
            }
            _ => unreachable!(),
        };
        Ok(Value::Int(out))
    }

    pub(super) fn apply_binop(
        &mut self,
        op: BinOp,
        l: Value,
        r: Value,
        line: usize,
    ) -> ExecResult<Value> {
        if let (Value::Int(a), Value::Int(b)) = (&l, &r) {
            match op {
                BinOp::Add => {
                    if let Some(v) = a.checked_add(*b) {
                        return Ok(Value::Int(v));
                    }
                }
                BinOp::Sub => {
                    if let Some(v) = a.checked_sub(*b) {
                        return Ok(Value::Int(v));
                    }
                }
                BinOp::Mul => {
                    if let Some(v) = a.checked_mul(*b) {
                        return Ok(Value::Int(v));
                    }
                }
                _ => {}
            }
        }
        match (op, &l, &r) {
            (BinOp::Add, Value::Str(a), Value::Str(b)) => {
                let mut out = String::with_capacity(a.len() + b.len());
                out.push_str(a);
                out.push_str(b);
                return Ok(Value::str(out));
            }
            (BinOp::Add, Value::Str(a), b) => {
                let mut out = String::with_capacity(a.len() + 8);
                out.push_str(a);
                out.push_str(&b.display());
                return Ok(Value::str(out));
            }
            (BinOp::Add, a, Value::Str(b)) => {
                let mut out = a.display();
                out.push_str(b);
                return Ok(Value::str(out));
            }
            (BinOp::Add, Value::Array(a), Value::Array(b)) => {
                let left = a.borrow();
                let right = b.borrow();
                let mut out = Vec::with_capacity(left.len() + right.len());
                out.extend(left.iter().cloned());
                out.extend(right.iter().cloned());
                return Ok(Value::array(out));
            }
            (BinOp::Add, Value::Dict(a), Value::Dict(b)) => {
                let merged = a.borrow().merged(&b.borrow());
                return Ok(Value::dict(merged));
            }
            (BinOp::Mul, Value::Str(s), n) if Self::int_repeat_count(n).is_some() => {
                return self.repeat_string(s, Self::int_repeat_count(n).unwrap_or(0), line);
            }
            (BinOp::Mul, n, Value::Str(s)) if Self::int_repeat_count(n).is_some() => {
                return self.repeat_string(s, Self::int_repeat_count(n).unwrap_or(0), line);
            }
            (BinOp::Mul, Value::Array(a), n) if Self::int_repeat_count(n).is_some() => {
                let count = Self::int_repeat_count(n).unwrap_or(0);
                return self.repeat_array(a, count, line);
            }
            (BinOp::Mul, n, Value::Array(a)) if Self::int_repeat_count(n).is_some() => {
                let count = Self::int_repeat_count(n).unwrap_or(0);
                return self.repeat_array(a, count, line);
            }
            (BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr, _, _) => {
                return self.apply_bitop(op, l, r, line);
            }
            _ => {}
        }
        self.numeric_binop(op, l, r, line)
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
