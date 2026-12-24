use std::rc::Rc;
use crate::bigint::BigInt;
use std::cell::RefCell;
use super::dict::Dict;
use super::env::Env;
use crate::ast::FunctionDef;
use std::collections::HashMap;
use crate::runtime::{Runtime, Signal};
use crate::sym::Sym;

pub type NativeImpl = fn(&mut Runtime, Vec<Value>) -> Result<Value, Signal>;

#[derive(Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Big(Rc<BigInt>),
    Str(Rc<str>),
    Array(Rc<RefCell<Vec<Value>>>),
    BoundNative { receiver: Box<Value>, name: Rc<str> },
    Dict(Rc<RefCell<Dict>>),
    Function(Rc<Function>),
    BoundMethod { function: Rc<Function>, instance: Rc<RefCell<Instance>> },
    Class(Rc<Class>),
    Instance(Rc<RefCell<Instance>>),
    Module(Rc<Module>),
    NativeFn { name: &'static str, func: NativeImpl },
    Partial(Rc<Partial>),
}

pub struct Function {
    pub def: Rc<FunctionDef>,
    pub closure: Env,
    pub fast: Option<Rc<crate::fastvm::FastCode>>,
}

#[derive(Clone)]
pub enum PartialArg {
    Unset,
    Hole,
    Value(Value),
}

pub struct Partial {
    pub callee: Value,
    pub pos: Vec<PartialArg>,
    pub kw: Vec<(Sym, PartialArg)>,
}

pub struct Class {
    pub name: String,
    pub parent: Option<Rc<Class>>,
    pub methods: HashMap<String, Rc<Function>>,
    pub defaults: HashMap<String, Value>,
}

pub struct Instance {
    pub class: Rc<Class>,
    pub fields: HashMap<String, Value>,
}

pub struct Module {
    pub name: String,
    pub fields: RefCell<HashMap<String, Value>>,
    live_env: RefCell<Option<Env>>,
}

impl Class {
    pub fn find_method(&self, name: &str) -> Option<&Rc<Function>> {
        if let Some(m) = self.methods.get(name) {
            return Some(m);
        }
        self.parent.as_ref().and_then(|p| p.find_method(name))
    }

    pub fn find_default(&self, name: &str) -> Option<&Value> {
        if let Some(v) = self.defaults.get(name) {
            return Some(v);
        }
        self.parent.as_ref().and_then(|p| p.find_default(name))
    }
}

impl Module {
    pub fn new(name: impl Into<String>) -> Rc<Module> {
        Rc::new(Module { name: name.into(), fields: RefCell::new(HashMap::new()), live_env: RefCell::new(None) })
    }

    pub fn set(&self, name: &str, value: Value) {
        self.fields.borrow_mut().insert(name.to_string(), value);
    }

    pub fn attach_env(&self, env: Env) {
        *self.live_env.borrow_mut() = Some(env);
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some(env) = self.live_env.borrow().as_ref() {
            if let Some(v) = env.get(Sym::new(name)) {
                return Some(v);
            }
        }
        self.fields.borrow().get(name).cloned()
    }

    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = self.fields.borrow().keys().cloned().collect();
        if let Some(env) = self.live_env.borrow().as_ref() {
            for k in env.names() {
                if !out.contains(&k) {
                    out.push(k);
                }
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.names().len()
    }
}