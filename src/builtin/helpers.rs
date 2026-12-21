use crate::value::*;
use crate::sym::Sym;


pub(super) type NativeEntry = (&'static str, NativeImpl);

pub(super) fn nf(name: &'static str, func: NativeImpl) -> Value {
    Value::NativeFn { name, func }
}

pub(super) fn set_functions(module: &Module, items: &[NativeEntry]) {
    for (name, func) in items {
        module.set(name, nf(name, *func));
    }
}

pub(super) fn define_functions(env: &Env, items: &[NativeEntry]) {
    for (name, func) in items {
        let _ = env.define(Sym::new(name), nf(name, *func), None);
    }
}