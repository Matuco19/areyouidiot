mod common;

#[test]
fn collection_and_conversion_builtins() {
    common::assert_stdout(
        "print(len(\"🙂a\"), str(12), int(\"42\"), bool(0))\nprint(sum([1, 2, 3]), min(3, 1, 2), max([3, 8, 4]))\nprint(sort([3, 1, 2]), reverse(\"abc\"), zip([1, 2], [\"a\", \"b\"]))\nprint(any([false, 1]), all([true, 1]), dict([[\"x\", 4]])[\"x\"])\n",
        "2 12 42 false\n6 1 8\n[1, 2, 3] cba [[1, \"a\"], [2, \"b\"]]\ntrue true 4\n",
    );
}

#[test]
fn character_conversion_and_numeric_helpers() {
    common::assert_stdout(
        "print(ord(\"A\"), chr(9731), abs(-8), type([1]))\n",
        "65 ☃ 8 array\n",
    );
}

#[test]
fn assert_builtin_reports_failure() {
    let output = common::run_source("assert(false, \"expected marker\")\n");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("assertion failed: expected marker"));
}
