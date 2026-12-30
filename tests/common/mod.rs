use std::io::Write;
use std::process::{Command, Output, Stdio};

pub fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_areyouidiot"))
}

pub fn run_source(source: &str) -> Output {
    let mut child = command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("language executable should start");

    child
        .stdin
        .take()
        .expect("stdin should be piped")
        .write_all(source.as_bytes())
        .expect("source should be written to stdin");
    child
        .wait_with_output()
        .expect("language process should exit")
}

#[allow(dead_code)]
pub fn assert_stdout(source: &str, expected: &str) {
    let output = run_source(source);
    assert_success(&output);
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[allow(dead_code)]
pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "process exited with {}; stdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}
