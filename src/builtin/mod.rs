mod registry;
mod helpers;
mod modules;
mod std;

use crate::runtime::Runtime;
use crate::value::{Env, Module};
use ::std::rc::Rc;

pub(crate) use std::{is_range_builtin, range_spec};

fn registry() -> registry::Registry {
    let mut registry = registry::Registry::new();
    registry.add_functions(std::FUNCTIONS);
    modules::register(&mut registry);
    registry
}

pub fn make_module(rt: &Runtime, name: &str) -> Option<Rc<Module>> {
    registry().make_module(rt, name)
}

pub fn install(env: &Env) {
    registry().install(env);
}