use crate::runtime::Runtime;
use crate::value::{Module, Env};
use std::rc::Rc;
use super::helpers::{define_functions, NativeEntry};


pub(super) type ModuleFactory = fn(&Runtime) -> Rc<Module>;

pub(super) struct Registry {
    functions: Vec<NativeEntry>,
    modules: Vec<(&'static str, ModuleFactory)>,
}

impl Registry {
    pub(super) fn new() -> Self {
        Self { functions: Vec::new(), modules: Vec::new() }
    }

    pub(super) fn add_functions(&mut self, entries: &[NativeEntry]) {
        self.functions.extend_from_slice(entries);
    }

    pub(super) fn add_module(&mut self, name: &'static str, build: ModuleFactory) {
        self.modules.push((name, build));
    }

    pub(super) fn install(&self, env: &Env) {
        define_functions(env, &self.functions);
    }

    pub(super) fn make_module(&self, rt: &Runtime, name: &str) -> Option<Rc<Module>> {
        self.modules
            .iter()
            .find(|(module_name, _)| *module_name == name)
            .map(|(_, build)| build(rt))
    }
}
