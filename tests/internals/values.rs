use crate::ast::TypeAnn;
use crate::bigint::BigInt;
use crate::sym::Sym;
use crate::value::{
    coerce_value, compare_values, contains_value, key_from_value, values_equal, Dict, Env, Key,
    Value,
};
use std::cmp::Ordering;
use std::rc::Rc;

#[test]
fn environments_resolve_parent_bindings_and_promote_storage() {
    let parent = Env::new_root();
    parent.define_untyped(Sym::new("shared"), Value::Int(7));
    let child = parent.child();
    child.define_untyped(Sym::new("local"), Value::Bool(true));
    assert!(matches!(child.get(Sym::new("shared")), Some(Value::Int(7))));
    assert!(matches!(
        child.get(Sym::new("local")),
        Some(Value::Bool(true))
    ));

    for index in 0..20 {
        child.define_untyped(Sym::new(&format!("key_{index}")), Value::Int(index));
    }
    assert!(matches!(
        child.get(Sym::new("key_19")),
        Some(Value::Int(19))
    ));
    assert!(child.names().contains(&"key_19".to_string()));
}

#[test]
fn type_coercion_checks_ranges_and_float_widths() {
    assert!(matches!(
        coerce_value(Value::Int(255), &TypeAnn::U8),
        Ok(Value::Int(255))
    ));
    assert!(coerce_value(Value::Int(256), &TypeAnn::U8).is_err());
    assert!(coerce_value(Value::Int(-1), &TypeAnn::U8).is_err());
    assert!(matches!(
        coerce_value(Value::Int(4), &TypeAnn::F32),
        Ok(Value::Float(4.0))
    ));
    assert!(matches!(
        coerce_value(Value::Int(9), &TypeAnn::BigInt),
        Ok(Value::Big(_))
    ));
    assert!(coerce_value(Value::Str(Rc::from("no")), &TypeAnn::I64).is_err());
}

#[test]
fn value_comparison_and_membership_are_consistent() {
    assert!(values_equal(&Value::Bool(true), &Value::Int(1)));
    assert_eq!(
        compare_values(&Value::Str(Rc::from("a")), &Value::Str(Rc::from("b"))),
        Ok(Ordering::Less)
    );
    assert!(contains_value(
        &Value::array(vec![Value::Int(1), Value::Int(2)]),
        &Value::Int(2)
    )
    .unwrap());
    assert!(contains_value(&Value::str("language"), &Value::str("ang")).unwrap());
    assert!(contains_value(&Value::str("language"), &Value::Int(1)).is_err());
}

#[test]
fn dictionary_updates_and_removals_keep_indexes_valid() {
    let mut dict = Dict::new();
    dict.insert(Key::Str(Rc::from("first")), Value::Int(1));
    dict.insert(Key::Str(Rc::from("second")), Value::Int(2));
    dict.insert(Key::Str(Rc::from("first")), Value::Int(3));
    assert_eq!(dict.len(), 2);
    assert!(matches!(dict.get_str("first"), Some(Value::Int(3))));
    assert!(matches!(
        dict.remove(&Key::Str(Rc::from("first"))),
        Some(Value::Int(3))
    ));
    assert!(matches!(dict.get_str("second"), Some(Value::Int(2))));
    assert_eq!(key_from_value(&Value::Float(2.0)), Ok(Key::Int(2)));
    assert_eq!(
        key_from_value(&Value::Big(Rc::new(BigInt::from_i64(3)))),
        Ok(Key::Int(3))
    );
}
