use crate::bigint::BigInt;
use crate::parser::parse_program_all;
use crate::runtime::{Runtime, Signal};
use crate::sym::Sym;
use crate::value::Value;
use std::path::Path;

#[test]
fn runtime_executes_parsed_ast_and_keeps_error_locations() {
    let source = "answer = 6 * 7\n";
    let statements = parse_program_all(source, 1).unwrap();
    let mut runtime = Runtime::new(Vec::new(), Some(Path::new("internal.ayi")));
    runtime.set_source("internal.ayi", source);
    assert!(runtime.exec_program(&statements).is_ok());
    assert!(matches!(
        runtime.globals.get(Sym::new("answer")),
        Some(Value::Int(42))
    ));

    let source = "missing_name\n";
    let statements = parse_program_all(source, 1).unwrap();
    runtime.set_source("failure.ayi", source);
    assert!(matches!(
        runtime.exec_program(&statements),
        Err(Signal::Error(_))
    ));
    let location = runtime
        .last_error()
        .expect("runtime failure should retain location");
    assert_eq!(location.file, "failure.ayi");
    assert_eq!(location.line, 1);
    assert_eq!(location.source_line, "missing_name");
}

#[test]
fn source_line_splitting_handles_crlf_and_empty_final_lines() {
    assert_eq!(
        crate::runtime::source_lines("first\r\nsecond\n"),
        vec!["first", "second", ""]
    );
}

#[test]
fn typed_bindings_reject_incompatible_updates() {
    let mut runtime = Runtime::new(Vec::new(), None);
    let source = "value:i64 = 4\nvalue = \"wrong\"\n";
    runtime.set_source("typed.ayi", source);
    let statements = parse_program_all(source, 1).unwrap();
    assert!(matches!(
        runtime.exec_program(&statements),
        Err(Signal::Error(_))
    ));
    assert!(runtime.last_error().is_some());
}

#[test]
fn integer_addition_promotes_overflow_to_bigint() {
    let mut runtime = Runtime::new(Vec::new(), None);
    let value = match runtime.add_values(Value::Int(i64::MAX), Value::Int(1)) {
        Ok(value) => value,
        Err(_) => panic!("integer overflow should promote to bigint"),
    };
    assert!(matches!(
        value,
        Value::Big(ref number) if **number == BigInt::parse_dec("9223372036854775808").unwrap()
    ));
}

#[test]
fn runtime_call_depth_is_restored_after_a_failed_call() {
    let mut runtime = Runtime::new(Vec::new(), None);
    let source = "fn:fail()[ err(\"failure\") ]\nfail()\n";
    runtime.set_source("call.ayi", source);
    let statements = parse_program_all(source, 1).unwrap();
    assert!(runtime.exec_program(&statements).is_err());
    assert_eq!(runtime.call_depth, 0);
}
