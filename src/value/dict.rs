use std::rc::Rc;
use crate::bigint::BigInt;
use std::collections::HashMap;
use super::model::Value;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Null,
    Bool(bool),
    Int(i64),
    Float(u64),
    Big(BigInt),
    Str(Rc<str>),
}

pub struct Dict {
    entries: Vec<(Key, Value)>,
    index: HashMap<Key, usize>,
}

impl Dict {
    pub fn new() -> Self {
        Dict { entries: Vec::new(), index: HashMap::new() }
    }
}