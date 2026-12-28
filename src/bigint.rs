//! bigint implementation from scratch, i will use this later when building ast, lexer and other things
use std::cmp::Ordering;
use std::fmt;

const BASE: u64 = 1_000_000_000;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct BigInt {
    neg: bool,
    limbs: Vec<u32>,
}

impl BigInt {
    pub fn zero() -> Self {
        Self { neg: false, limbs: Vec::new() }
    }
    
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
        if self.limbs.is_empty() {
            self.neg = false;
        }
    }

    fn cmp_abs(a: &[u32], b: &[u32]) -> Ordering {
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for i in (0..a.len()).rev() {
            if a[i] != b[i] {
                return a[i].cmp(&b[i]);
            }
        }
        Ordering::Equal
    }

    pub fn one() -> Self {
        Self { neg: false, limbs: vec![1] }
    }

    pub fn from_i64(n: i64) -> Self {
        let neg = n < 0;
        let mut mag = (n as i128).unsigned_abs() as u128;
        let mut limbs = Vec::new();
        while mag > 0 {
            limbs.push((mag % BASE as u128) as u32);
            mag /= BASE as u128;
        }
        let mut out = BigInt { neg, limbs };
        out.normalize();
        out
    }

    pub fn is_neg(&self) -> bool {
        self.neg && !self.is_zero()
    }

    pub fn to_i64(&self) -> Option<i64> {
        if self.limbs.len() > 3 {
            return None;
        }
        let mut mag: u128 = 0;
        for &limb in self.limbs.iter().rev() {
            mag = mag * BASE as u128 + limb as u128;
        }
        if self.neg {
            if mag == (i64::MAX as u128) + 1 {
                Some(i64::MIN)
            } else if mag <= i64::MAX as u128 {
                Some(-(mag as i64))
            } else {
                None
            }
        } else if mag <= i64::MAX as u128 {
            Some(mag as i64)
        } else {
            None
        }
    }

    pub fn abs(&self) -> Self {
        Self { neg: false, limbs: self.limbs.clone() }
    }

    pub fn negated(&self) -> Self {
        let mut out = self.clone();
        if !out.is_zero() {
            out.neg = !out.neg;
        }
        out
    }

    pub fn to_f64(&self) -> f64 {
        let mut out = 0.0f64;
        for &limb in self.limbs.iter().rev() {
            out = out * BASE as f64 + limb as f64;
        }
        if self.neg {
            -out
        } else {
            out
        }
    }

    fn mul_small(&self, m: u32) -> Self {
        if m == 0 || self.is_zero() {
            return Self::zero();
        }
        let mut out = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry = 0u64;
        for &limb in &self.limbs {
            let p = limb as u64 * m as u64 + carry;
            out.push((p % BASE) as u32);
            carry = p / BASE;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        Self { neg: self.neg, limbs: out }
    }
    
    fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let n = a.len().max(b.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let av = *a.get(i).unwrap_or(&0) as u64;
            let bv = *b.get(i).unwrap_or(&0) as u64;
            let s = av + bv + carry;
            out.push((s % BASE) as u32);
            carry = s / BASE;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        out
    }    

    fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut out = Vec::with_capacity(a.len());
        let mut borrow = 0i64;
        for i in 0..a.len() {
            let av = a[i] as i64;
            let bv = *b.get(i).unwrap_or(&0) as i64;
            let mut d = av - bv - borrow;
            if d < 0 {
                d += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
        }
        while out.last() == Some(&0) {
            out.pop();
        }
        out
    }

    pub fn add(&self, other: &Self) -> Self {
        if self.neg == other.neg {
            let mut out = BigInt {
                neg: self.neg,
                limbs: Self::add_abs(&self.limbs, &other.limbs),
            };
            out.normalize();
            out
        } else {
            match Self::cmp_abs(&self.limbs, &other.limbs) {
                Ordering::Equal => Self::zero(),
                Ordering::Greater => {
                    let mut out = BigInt {
                        neg: self.neg,
                        limbs: Self::sub_abs(&self.limbs, &other.limbs),
                    };
                    out.normalize();
                    out
                }
                Ordering::Less => {
                    let mut out = BigInt {
                        neg: other.neg,
                        limbs: Self::sub_abs(&other.limbs, &self.limbs),
                    };
                    out.normalize();
                    out
                }
            }
        }
    }

    pub fn cmp(&self, other: &Self) -> Ordering {
        match (self.neg, other.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => Self::cmp_abs(&self.limbs, &other.limbs),
            (true, true) => Self::cmp_abs(&other.limbs, &self.limbs),
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.negated())
    }

    fn add_small(&self, a: u32) -> Self {
        if a == 0 {
            return self.clone();
        }
        if self.neg {
            // (-x) + a
            let small = BigInt { neg: false, limbs: if a == 0 { vec![] } else { vec![a] } };
            return small.sub(&self.negated());
        }
        let mut out = self.clone();
        let mut carry = a as u64;
        for limb in out.limbs.iter_mut() {
            let s = *limb as u64 + carry;
            *limb = (s % BASE) as u32;
            carry = s / BASE;
            if carry == 0 {
                break;
            }
        }
        if carry > 0 {
            out.limbs.push(carry as u32);
        }
        out.normalize();
        out
    }

    /// parse a sign-magnitude digit string in the given radix; underscores are allowed between digits and no radix prefix is expected
    pub fn parse_digits(s: &str, radix: u32) -> Option<Self> {
        if !(2..=36).contains(&radix) {
            return None;
        }
        let s = s.trim();
        let (neg, body) = match s.as_bytes().first() {
            Some(b'-') => (true, &s[1..]),
            Some(b'+') => (false, &s[1..]),
            _ => (false, s),
        };
        if body.is_empty() {
            return None;
        }
        let mut out = BigInt::zero();
        let mut prev_digit = false;
        for ch in body.chars() {
            if ch == '_' {
                if !prev_digit {
                    return None;
                }
                prev_digit = false;
                continue;
            }
            let d = ch.to_digit(radix)?;
            prev_digit = true;
            out = out.mul_small(radix).add_small(d);
        }
        if !prev_digit {
            return None;
        }
        out.neg = neg && !out.is_zero();
        Some(out)
    }

    pub fn parse_dec(s: &str) -> Option<Self> {
        Self::parse_digits(s, 10)
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let cur = out[i + j] as u64 + a as u64 * b as u64 + carry;
                out[i + j] = (cur % BASE) as u32;
                carry = cur / BASE;
            }
            let mut k = i + other.limbs.len();
            while carry > 0 {
                let cur = out[k] as u64 + carry;
                out[k] = (cur % BASE) as u32;
                carry = cur / BASE;
                k += 1;
                if k == out.len() && carry > 0 {
                    out.push(0);
                }
            }
        }
        let mut res = BigInt { neg: self.neg != other.neg, limbs: out };
        res.normalize();
        res
    }

    /// this algorithm looks a mess, i will optimize it later but it works for now [TODO]
    fn div_mod_abs(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
        debug_assert!(!b.is_empty());
        if Self::cmp_abs(a, b) == Ordering::Less {
            return (Vec::new(), a.to_vec());
        }
        let divisor = BigInt { neg: false, limbs: b.to_vec() };
        let mut q = vec![0u32; a.len()];
        let mut rem: Vec<u32> = Vec::new();
        for i in (0..a.len()).rev() {
            // rem = rem * BASE + a[i]
            rem.insert(0, a[i]);
            while rem.last() == Some(&0) {
                rem.pop();
            }
            let mut lo = 0u64;
            let mut hi = BASE - 1;
            let mut best = 0u64;
            while lo <= hi {
                let mid = (lo + hi) / 2;
                let prod = divisor.mul_small(mid as u32);
                match Self::cmp_abs(&prod.limbs, &rem) {
                    Ordering::Greater => {
                        if mid == 0 {
                            break;
                        }
                        hi = mid - 1;
                    }
                    Ordering::Equal => {
                        best = mid;
                        break;
                    }
                    Ordering::Less => {
                        best = mid;
                        lo = mid + 1;
                    }
                }
            }
            q[i] = best as u32;
            if best > 0 {
                let prod = divisor.mul_small(best as u32);
                rem = Self::sub_abs(&rem, &prod.limbs);
            }
        }
        while q.last() == Some(&0) {
            q.pop();
        }
        (q, rem)
    }

    pub fn pow(&self, mut exp: u32) -> Self {
        let mut base = self.clone();
        let mut acc = Self::one();
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(&base);
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(&base);
            }
        }
        acc
    }

    pub fn div_mod_trunc(&self, other: &Self) -> Option<(Self, Self)> {
        if other.is_zero() {
            return None;
        }
        let (ql, rl) = Self::div_mod_abs(&self.limbs, &other.limbs);
        let mut q = BigInt { neg: self.neg != other.neg, limbs: ql };
        q.normalize();
        let mut r = BigInt { neg: self.neg, limbs: rl };
        r.normalize();
        Some((q, r))
    }

    pub fn div_mod_floor(&self, other: &Self) -> Option<(Self, Self)> {
        let (mut q, r) = self.div_mod_trunc(other)?;
        if !r.is_zero() && (self.neg != other.neg) {
            q = q.sub(&Self::one());
            let r2 = self.sub(&q.mul(other));
            return Some((q, r2));
        }
        Some((q, r))
    }

}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.limbs.is_empty() {
            return f.write_str("0");
        }
        if self.neg {
            f.write_str("-")?;
        }
        let mut it = self.limbs.iter().rev();
        if let Some(first) = it.next() {
            write!(f, "{}", first)?;
        }
        for limb in it {
            write!(f, "{:09}", limb)?;
        }
        Ok(())
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(BigInt::cmp(self, other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        BigInt::cmp(self, other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_dec(s: &str) -> BigInt {
        BigInt::parse_dec(s).unwrap()
    }

    #[test]
    fn arithmetic_and_division() {
        let a = parse_dec("191919191919190123456789");
        let c = parse_dec("19999999999999999999999999999999999");
        assert_eq!(a.add(&c).to_string(), "20000000000191919191919190123456788");
        let (q, r) = a.div_mod_floor(&c).unwrap();
        assert_eq!(q.to_string(), "0");
        assert_eq!(r.to_string(), "191919191919190123456789");
        assert_eq!(q.mul(&c).add(&r), a);
        let (q, r) = parse_dec("-7").div_mod_floor(&parse_dec("2")).unwrap();
        assert_eq!((q.to_string(), r.to_string()), ("-4".into(), "1".into()));
        let (q, r) = parse_dec("-7").div_mod_trunc(&parse_dec("2")).unwrap();
        assert_eq!((q.to_string(), r.to_string()), ("-3".into(), "-1".into()));
    }

    #[test]
    fn underscore_validation() {
        for si in [
            "1_0",
            "10_9",
            "100_000_011",
            "1_2_3_4",
            "0_0",
            "-1_000",
            "+1_000",
        ] {
            assert!(BigInt::parse_dec(si).is_some(), "{si}");
        }

        for sv in [
            "_192",
            "192_",
            "1__2",
            "1___2",
            "_",
            "__",
            "+_1",
            "-_1",
            "1_.2",
        ] {
            assert!(BigInt::parse_dec(sv).is_none(), "{sv}");
        }

        assert!(BigInt::parse_digits("f_f", 16).is_some());
        assert!(BigInt::parse_digits("f_g", 16).is_none());
        assert!(BigInt::parse_digits("1_0", 2).is_some());
        assert!(BigInt::parse_digits("1_2", 2).is_none());
    }

    #[test]
    fn limits_and_pow() {
        assert_eq!(BigInt::from_i64(i64::MIN).to_string(), "-9223372036854775808");
        assert_eq!(BigInt::from_i64(i64::MIN).to_i64(), Some(i64::MIN));
        assert_eq!(parse_dec("2").pow(100).to_string(), "1267650600228229401496703205376");
        assert_eq!(BigInt::parse_digits("ff", 16).unwrap().to_string(), "255");
    }
}
