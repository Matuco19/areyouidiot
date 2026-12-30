use crate::bigint::BigInt;
use std::cmp::Ordering;

#[test]
fn decimal_and_radix_parsing_normalize_values() {
    assert_eq!(BigInt::parse_dec("000123").unwrap().to_string(), "123");
    assert_eq!(BigInt::parse_digits("ff", 16).unwrap().to_string(), "255");
    assert_eq!(BigInt::parse_dec("-0").unwrap().to_string(), "0");
    assert_eq!(BigInt::parse_dec("12x"), None);
}

#[test]
fn arithmetic_handles_signs_and_i64_boundaries() {
    let a = BigInt::parse_dec("9223372036854775808").unwrap();
    let b = BigInt::from_i64(-9);
    assert_eq!(a.to_string(), "9223372036854775808");
    assert_eq!(a.add(&b).to_string(), "9223372036854775799");
    assert_eq!(b.mul(&BigInt::from_i64(-7)).to_string(), "63");
    assert_eq!(BigInt::from_i64(i64::MIN).to_i64(), Some(i64::MIN));
    assert_eq!(a.to_i64(), None);
    assert_eq!(BigInt::from_i64(5).pow(4).to_string(), "625");
    assert_eq!(
        BigInt::from_i64(5).cmp(&BigInt::from_i64(5)),
        Ordering::Equal
    );
}

#[test]
fn division_obeys_truncating_and_floor_semantics() {
    let a = BigInt::from_i64(-8);
    let b = BigInt::from_i64(3);
    assert_eq!(
        a.div_mod_trunc(&b),
        Some((BigInt::from_i64(-2), BigInt::from_i64(-2)))
    );
    assert_eq!(
        a.div_mod_floor(&b),
        Some((BigInt::from_i64(-3), BigInt::from_i64(1)))
    );
    assert_eq!(a.div_mod_floor(&BigInt::zero()), None);
}
