// bigint implementation from scratch, i will use this later when building ast; still WIP
use std::cmp::Ordering;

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

}