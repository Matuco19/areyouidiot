use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::env;
use std::rc::Rc;
use super::super::helpers::{NativeEntry, set_functions, exact};

pub(super) fn build(rt: &Runtime) -> Rc<Module> {
    let m = Module::new("os");
    m.set("name", Value::str(env::consts::OS));
    m.set("platform", Value::str(env::consts::OS));
    m.set("arch", Value::str(env::consts::ARCH));
    m.set("args", Value::array(rt.script_args.iter().map(Value::str).collect()));
    m.set("sep", Value::str(std::path::MAIN_SEPARATOR.to_string()));
    m.set("linesep", Value::str(if cfg!(windows) { "\r\n" } else { "\n" }));
    let funcs: &[NativeEntry] = &[
        ("getcwd", os_getcwd),
    ];
    set_functions(&m, funcs);
    m
}

fn os_getcwd(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.getcwd", &args, 0)?;
    let p = env::current_dir().map_err(|e| rt.fail(format!("os.getcwd: {}", e)))?;
    Ok(Value::str(p.to_string_lossy().into_owned()))
}