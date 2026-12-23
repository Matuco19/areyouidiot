use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::env;
use std::rc::Rc;
use super::super::helpers::{NativeEntry, set_functions, exact, arity, want_int, want_str};
use std::io::Write;
use std::path::Path;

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
        ("exit", os_exit),
        ("exists", os_exists),
        ("chdir", os_chdir),
    ];
    set_functions(&m, funcs);
    m
}

fn os_getcwd(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.getcwd", &args, 0)?;
    let p = env::current_dir().map_err(|e| rt.fail(format!("os.getcwd: {}", e)))?;
    Ok(Value::str(p.to_string_lossy().into_owned()))
}

fn os_exit(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "os.exit", &args, 0, 1)?;
    let code = match args.first() {
        None => 0,
        Some(Value::Null) => 0,
        Some(v) => want_int(rt, v, "exit code")?,
    };
    let _ = std::io::stdout().flush();
    std::process::exit(code as i32);
}

fn os_exists(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.exists", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    Ok(Value::Bool(Path::new(&*p).exists()))
}

fn os_chdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.chdir", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    env::set_current_dir(&*p).map_err(|e| rt.fail(format!("os.chdir('{}'): {}", p, e)))?;
    Ok(Value::Null)
}