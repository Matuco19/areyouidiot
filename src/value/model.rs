use std::rc::Rc;
use crate::bigint::BigInt;
use std::cell::RefCell;
use super::dict::Dict;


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
}