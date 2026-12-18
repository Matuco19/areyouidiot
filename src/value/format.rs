use super::dict::Dict;
use super::model::Value;
use std::cell::RefCell;

use std::rc::Rc;

impl Value {
    pub fn str(s: impl AsRef<str>) -> Value {
        Value::Str(Rc::from(s.as_ref()))
    }

    pub fn array(items: Vec<Value>) -> Value {
        Value::Array(Rc::new(RefCell::new(items)))
    }

    pub fn dict(d: Dict) -> Value {
        Value::Dict(Rc::new(RefCell::new(d)))
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Big(_) => "bigint",
            Value::Str(_) => "str",
            Value::Array(_) => "array",
            Value::Dict(_) => "dict",
            Value::Function(_) => "fn",
            Value::BoundNative { .. } => "fn",
            Value::BoundMethod { .. } => "fn",
            Value::Class(_) => "class",
            Value::Instance(_) => "object",
            Value::Module(_) => "module",
            Value::Native(n) => n.type_name(),
        }
    }
}