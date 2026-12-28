mod registry;
mod helpers;
mod modules;
mod methods;

mod std;
mod random;

use crate::runtime::{Runtime, ExecResult};
use crate::value::{Env, Module, Value};
use ::std::rc::Rc;

pub(crate) use std::{is_range_builtin, range_spec};

fn registry() -> registry::Registry {
    let mut registry = registry::Registry::new();
    registry.add_functions(std::FUNCTIONS);
    registry.add_functions(random::FUNCTIONS);
    modules::register(&mut registry);
    registry
}

pub fn make_module(rt: &Runtime, name: &str) -> Option<Rc<Module>> {
    registry().make_module(rt, name)
}

pub fn install(env: &Env) {
    registry().install(env);
}

pub fn has_method(obj: &Value, name: &str) -> bool {
    methods::has_method(obj, name)
}

pub fn call_method(rt: &mut Runtime, receiver: &Value, name: &str, args: Vec<Value>) -> Option<ExecResult<Value>> {
    methods::call_method(rt, receiver, name, args)
}
