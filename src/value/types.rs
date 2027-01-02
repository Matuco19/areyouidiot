use super::model::{Class, Value};
use super::ops::values_equal;
use crate::ast::{Literal, Pattern, TypeAnn};
use crate::bigint::BigInt;
use std::rc::Rc;

fn class_matches(class: &Class, wanted: &str) -> bool {
    if class.name == wanted {
        return true;
    }
    match &class.parent {
        Some(p) => class_matches(p, wanted),
        None => false,
    }
}

fn type_mismatch(ty: &TypeAnn, value: &Value) -> String {
    format!(
        "expected value of type '{}', got '{}'",
        ty.name(),
        value.type_name()
    )
}

fn coerce_signed_int(ty: &TypeAnn, value: Value, min: i128, max: i128) -> Result<Value, String> {
    let out_of_range = |text: &str| {
        format!(
            "integer {} is out of range for type '{}' ({}..={})",
            text,
            ty.name(),
            min,
            max
        )
    };
    match value {
        Value::Int(i) => {
            let v = i as i128;
            if v < min || v > max {
                Err(out_of_range(&i.to_string()))
            } else {
                Ok(Value::Int(i))
            }
        }
        Value::Big(b) => {
            let text = format!("{}", b);
            let fits = text
                .parse::<i128>()
                .map(|v| v >= min && v <= max)
                .unwrap_or(false);
            if !fits {
                return Err(out_of_range(&text));
            }
            match b.to_i64() {
                Some(small) => Ok(Value::Int(small)),
                None => Ok(Value::Big(b)),
            }
        }
        other => Err(type_mismatch(ty, &other)),
    }
}

fn coerce_unsigned_int(ty: &TypeAnn, value: Value, max: u128) -> Result<Value, String> {
    let out_of_range = |text: &str| {
        format!(
            "integer {} is out of range for type '{}' (0..={})",
            text,
            ty.name(),
            max
        )
    };
    match value {
        Value::Int(i) => {
            if i < 0 || (i as u128) > max {
                Err(out_of_range(&i.to_string()))
            } else {
                Ok(Value::Int(i))
            }
        }
        Value::Big(b) => {
            let text = format!("{}", b);
            match text.parse::<u128>() {
                Ok(v) if v <= max => match b.to_i64() {
                    Some(small) => Ok(Value::Int(small)),
                    None => Ok(Value::Big(b)),
                },
                _ => Err(out_of_range(&text)),
            }
        }
        other => Err(type_mismatch(ty, &other)),
    }
}

fn coerce_float_quantized(
    ty: &TypeAnn,
    value: Value,
    quantize: fn(f64) -> f64,
) -> Result<Value, String> {
    let f = match value {
        Value::Float(f) => f,
        Value::Int(i) => i as f64,
        Value::Big(b) => b.to_f64(),
        other => return Err(type_mismatch(ty, &other)),
    };
    Ok(Value::Float(quantize(f)))
}

#[inline]
fn round_ties_even(x: f64) -> f64 {
    x.round_ties_even()
}

fn split_normal_f64(ax: f64) -> (i32, f64) {
    let bits = ax.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1023;
    let mant_bits = bits & ((1u64 << 52) - 1);
    let mant = f64::from_bits(mant_bits | (1023u64 << 52));
    (exp, mant)
}

/// IEEE 754 bin16; 1 sign bit, 5 expon bits (bias 15), 10 mantissa bits
pub fn quantize_f16(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return x;
    }
    let sign = x.is_sign_negative();
    let ax = x.abs();
    if ax == 0.0 {
        return if sign { -0.0 } else { 0.0 };
    }
    let min_normal = 2f64.powi(-14);
    let min_sub = 2f64.powi(-24);
    let value = if ax < min_normal {
        let q = round_ties_even(ax / min_sub);
        if q >= 1024.0 {
            min_normal
        } else {
            q * min_sub
        }
    } else {
        let (mut e, mant) = split_normal_f64(ax);
        let mut q = round_ties_even((mant - 1.0) * 1024.0) as i32;
        if q == 1024 {
            e += 1;
            q = 0;
        }
        if e > 15 {
            return if sign {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            };
        }
        (1.0 + q as f64 / 1024.0) * 2f64.powi(e)
    };
    if sign {
        -value
    } else {
        value
    }
}

/// 1 sign bit, 4 expon bits (bias 7), 3 mantissa bits; exponent 15 with mantissa 7 is nan; there are no infinities
pub fn quantize_f8(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    let sign = x.is_sign_negative();
    if x.is_infinite() {
        return if sign { -448.0 } else { 448.0 };
    }
    let ax = x.abs();
    if ax == 0.0 {
        return if sign { -0.0 } else { 0.0 };
    }
    let min_normal = 2f64.powi(-6);
    let min_sub = 2f64.powi(-9);
    let value = if ax < min_normal {
        let q = round_ties_even(ax / min_sub);
        if q >= 8.0 {
            min_normal
        } else {
            q * min_sub
        }
    } else {
        let (mut e, mant) = split_normal_f64(ax);
        let mut q = round_ties_even((mant - 1.0) * 8.0) as i32;
        if q == 8 {
            e += 1;
            q = 0;
        }
        if e > 8 {
            448.0
        } else {
            if e == 8 && q > 6 {
                q = 6;
            }
            (1.0 + q as f64 / 8.0) * 2f64.powi(e)
        }
    };
    if sign {
        -value
    } else {
        value
    }
}

pub fn coerce_value(value: Value, ty: &TypeAnn) -> Result<Value, String> {
    let mismatch = |value: &Value| type_mismatch(ty, value);
    match ty {
        TypeAnn::Any => Ok(value),
        TypeAnn::Int | TypeAnn::I64 => match value {
            Value::Int(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::I32 => coerce_signed_int(ty, value, i32::MIN as i128, i32::MAX as i128),
        TypeAnn::I16 => coerce_signed_int(ty, value, i16::MIN as i128, i16::MAX as i128),
        TypeAnn::I8 => coerce_signed_int(ty, value, i8::MIN as i128, i8::MAX as i128),
        TypeAnn::I128 => coerce_signed_int(ty, value, i128::MIN, i128::MAX),
        TypeAnn::U8 => coerce_unsigned_int(ty, value, u8::MAX as u128),
        TypeAnn::U16 => coerce_unsigned_int(ty, value, u16::MAX as u128),
        TypeAnn::U32 => coerce_unsigned_int(ty, value, u32::MAX as u128),
        TypeAnn::U64 => coerce_unsigned_int(ty, value, u64::MAX as u128),
        TypeAnn::U128 => coerce_unsigned_int(ty, value, u128::MAX),
        TypeAnn::F64 => match value {
            Value::Float(_) => Ok(value),
            Value::Int(i) => Ok(Value::Float(i as f64)),
            Value::Big(b) => {
                let f = b.to_f64();
                if f.is_finite() {
                    Ok(Value::Float(f))
                } else {
                    Err("bigint is too large to fit in f64".into())
                }
            }
            other => Err(mismatch(&other)),
        },
        TypeAnn::F32 => coerce_float_quantized(ty, value, |f| (f as f32) as f64),
        TypeAnn::F16 => coerce_float_quantized(ty, value, quantize_f16),
        TypeAnn::F8 => coerce_float_quantized(ty, value, quantize_f8),
        TypeAnn::Str => match value {
            Value::Str(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::Bool => match value {
            Value::Bool(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::BigInt => match value {
            Value::Big(_) => Ok(value),
            Value::Int(i) => Ok(Value::Big(Rc::new(BigInt::from_i64(i)))),
            other => Err(mismatch(&other)),
        },
        TypeAnn::Array => match value {
            Value::Array(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::Dict => match value {
            Value::Dict(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::Fn => match value {
            Value::Function(_)
            | Value::Partial(_)
            | Value::NativeFn { .. }
            | Value::BoundMethod { .. }
            | Value::BoundNative { .. }
            | Value::Class(_) => Ok(value),
            other => Err(mismatch(&other)),
        },
        TypeAnn::Named(name) => match &value {
            Value::Instance(inst) => {
                let wanted = name.rsplit('.').next().unwrap_or(name);
                let matched = class_matches(&inst.borrow().class, wanted);
                if matched {
                    Ok(value)
                } else {
                    let got = inst.borrow().class.name.clone();
                    Err(format!(
                        "expected instance of class '{}', got instance of '{}'",
                        name, got
                    ))
                }
            }
            other => Err(mismatch(other)),
        },
    }
}

pub fn value_matches_type(value: &Value, ty: &TypeAnn) -> bool {
    match ty {
        TypeAnn::Any => true,
        TypeAnn::Int | TypeAnn::I64 => matches!(value, Value::Int(_)),
        TypeAnn::I32 => {
            matches!(value, Value::Int(i) if (i32::MIN as i64..=i32::MAX as i64).contains(i))
        }
        TypeAnn::I16 => {
            matches!(value, Value::Int(i) if (i16::MIN as i64..=i16::MAX as i64).contains(i))
        }
        TypeAnn::I8 => {
            matches!(value, Value::Int(i) if (i8::MIN as i64..=i8::MAX as i64).contains(i))
        }
        TypeAnn::I128 => matches!(value, Value::Int(_)),
        TypeAnn::U8 => matches!(value, Value::Int(i) if (0..=u8::MAX as i64).contains(i)),
        TypeAnn::U16 => matches!(value, Value::Int(i) if (0..=u16::MAX as i64).contains(i)),
        TypeAnn::U32 => matches!(value, Value::Int(i) if (0..=u32::MAX as i64).contains(i)),
        TypeAnn::U64 | TypeAnn::U128 => matches!(value, Value::Int(i) if *i >= 0),
        TypeAnn::F64 => matches!(value, Value::Float(_)),
        TypeAnn::F32 => {
            matches!(value, Value::Float(f) if f.is_nan() || ((*f as f32) as f64) == *f)
        }
        TypeAnn::F16 => matches!(value, Value::Float(f) if f.is_nan() || quantize_f16(*f) == *f),
        TypeAnn::F8 => matches!(value, Value::Float(f) if f.is_nan() || quantize_f8(*f) == *f),
        TypeAnn::Str => matches!(value, Value::Str(_)),
        TypeAnn::Bool => matches!(value, Value::Bool(_)),
        TypeAnn::BigInt => matches!(value, Value::Big(_)),
        TypeAnn::Array => matches!(value, Value::Array(_)),
        TypeAnn::Dict => matches!(value, Value::Dict(_)),
        TypeAnn::Fn => value.is_callable(),
        TypeAnn::Named(name) => match value {
            Value::Instance(inst) => {
                let wanted = name.rsplit('.').next().unwrap_or(name);
                class_matches(&inst.borrow().class, wanted)
            }
            _ => false,
        },
    }
}

#[inline]
pub fn pattern_matches(value: &Value, pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Wildcard => true,
        Pattern::Type(ty) => value_matches_type(value, ty),
        Pattern::Str(s) => matches!(value, Value::Str(v) if v == s),
        Pattern::Or(patterns) => patterns.iter().any(|p| pattern_matches(value, p)),
        Pattern::Literal(lit) => match (lit, value) {
            (Literal::Null, Value::Null) => true,
            (Literal::Bool(a), Value::Bool(b)) => a == b,
            (Literal::Int(a), Value::Int(b)) => a == b,
            (Literal::Float(a), Value::Float(b)) => a == b,
            (Literal::Big(a), Value::Big(b)) => a == b,
            (
                Literal::Bool(_) | Literal::Int(_) | Literal::Float(_) | Literal::Big(_),
                Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::Big(_),
            ) => {
                let lit = match lit {
                    Literal::Bool(b) => Value::Bool(*b),
                    Literal::Int(i) => Value::Int(*i),
                    Literal::Float(f) => Value::Float(*f),
                    Literal::Big(b) => Value::Big(b.clone()),
                    _ => unreachable!(),
                };
                values_equal(&lit, value)
            }
            _ => false,
        },
    }
}
