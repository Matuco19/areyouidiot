use crate::runtime::Runtime;
use crate::value::*;
use std::rc::Rc;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("regex");
    m
}
