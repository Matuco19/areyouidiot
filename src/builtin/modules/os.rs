use crate::runtime::Runtime;
use crate::value::*;
use std::env;
use std::rc::Rc;

pub(super) fn build(rt: &Runtime) -> Rc<Module> {
    let m = Module::new("os");
    m.set("name", Value::str(env::consts::OS));
    m.set("platform", Value::str(env::consts::OS));
    m.set("arch", Value::str(env::consts::ARCH));
    m.set("args", Value::array(rt.script_args.iter().map(Value::str).collect()));
    m.set("sep", Value::str(std::path::MAIN_SEPARATOR.to_string()));
    m
}