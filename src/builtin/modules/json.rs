use super::super::helpers::nf;
use crate::json;
use crate::runtime::Runtime;
use crate::value::*;
use std::rc::Rc;

pub(super) fn build(_rt: &Runtime) -> Rc<Module> {
    let m = Module::new("json");
    m.set("parse", nf("json.parse", json::json_parse_builtin));
    m.set(
        "stringify",
        nf("json.stringify", json::json_stringify_builtin),
    );
    m.set("dump", nf("json.dump", json::json_dump_builtin));
    m.set("load", nf("json.load", json::json_load_builtin));
    m
}
