mod common;

#[test]
fn syntax_errors_return_nonzero_and_include_source_location() {
    let output = common::run_source("x = 1\nif[true][\n print(\"missing close\")\n");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("syntax error:"), "{stderr}");
    assert!(stderr.contains("<stdin>:"), "{stderr}");
    assert!(stderr.contains("expected ']' to close block"), "{stderr}");
}

#[test]
fn runtime_errors_return_nonzero_and_include_source_location() {
    let output = common::run_source("print(missing_name)\n");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"), "{stderr}");
    assert!(stderr.contains("<stdin>:1:"), "{stderr}");
}

#[test]
fn lexical_errors_are_reported_without_running_partial_program() {
    let output = common::run_source("print(\"before\")\nprint(0x)\n");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid base-16 integer literal"));
}
