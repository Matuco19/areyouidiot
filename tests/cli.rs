mod common;

use std::process::Stdio;

#[test]
fn help_and_version_options_succeed() {
    let help = common::command()
        .arg("--help")
        .stdin(Stdio::null())
        .output()
        .expect("help command should run");
    common::assert_success(&help);
    assert!(String::from_utf8_lossy(&help.stdout).contains("USAGE:"));

    let version = common::command()
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .expect("version command should run");
    common::assert_success(&version);
    assert!(String::from_utf8_lossy(&version.stdout).starts_with("areyouidiot "));
}

#[test]
fn unknown_options_fail_with_usage_hint() {
    let output = common::command()
        .arg("--not-an-option")
        .stdin(Stdio::null())
        .output()
        .expect("CLI command should run");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("try --help"));
}
