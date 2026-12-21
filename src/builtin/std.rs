use super::helpers::{ NativeEntry };
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::io::Write;

pub(super) const FUNCTIONS: &[NativeEntry] = &[
    ("print", builtin_print),
];

fn builtin_print(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    let mut line = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            line.push(' ');
        }
        line.push_str(&a.display());
    }
    line.push('\n');
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(line.as_bytes()).map_err(|e| rt.fail(format!("cannot write to stdout: {}", e)))?;
    Ok(Value::Null)
}