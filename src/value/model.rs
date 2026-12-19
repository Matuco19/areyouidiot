use std::rc::Rc;
use crate::bigint::BigInt;
use std::cell::RefCell;
use super::dict::Dict;
use super::env::Env;
use crate::ast::FunctionDef;
use std::collections::HashMap;
use crate::runtime::{Runtime, Signal};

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
    Native(Rc<NativeObject>),
    NativeFn { name: &'static str, func: NativeImpl },
}


pub enum NativeObject {

}

impl NativeObject {
    pub fn type_name(&self) -> &'static str {
        todo!("native objs type name")
    }
}

pub struct Function {
    pub def: Rc<FunctionDef>,
    pub closure: Env,
    pub fast: Option<Rc<crate::fastvm::FastCode>>,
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

