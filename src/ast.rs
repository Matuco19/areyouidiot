//! ast still wip
use crate::bigint::BigInt;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum TypeAnn {
    Any,
    Int,
    I64,
    I32,
    I16,
    I8,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F64,
    F32,
    F16,
    F8,
    Str,
    Bool,
    BigInt,
    Array,
    Dict,
    Fn,
    Named(String),
}

impl TypeAnn {
    pub fn parse(name: &str) -> TypeAnn {
        match name {
            "any" => TypeAnn::Any,
            "int" => TypeAnn::Int,
            "i64" => TypeAnn::I64,
            "i32" => TypeAnn::I32,
            "i16" => TypeAnn::I16,
            "i8" => TypeAnn::I8,
            "i128" => TypeAnn::I128,
            "u8" => TypeAnn::U8,
            "u16" => TypeAnn::U16,
            "u32" => TypeAnn::U32,
            "u64" => TypeAnn::U64,
            "u128" => TypeAnn::U128,
            "f64" | "float" => TypeAnn::F64,
            "f32" => TypeAnn::F32,
            "f16" => TypeAnn::F16,
            "f8" => TypeAnn::F8,
            "str" | "string" => TypeAnn::Str,
            "bool" => TypeAnn::Bool,
            "bigint" => TypeAnn::BigInt,
            "array" | "list" => TypeAnn::Array,
            "dict" => TypeAnn::Dict,
            "fn" => TypeAnn::Fn,
            other => TypeAnn::Named(other.to_string()),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            TypeAnn::Any => "any",
            TypeAnn::Int => "int",
            TypeAnn::I64 => "i64",
            TypeAnn::I32 => "i32",
            TypeAnn::I16 => "i16",
            TypeAnn::I8 => "i8",
            TypeAnn::I128 => "i128",
            TypeAnn::U8 => "u8",
            TypeAnn::U16 => "u16",
            TypeAnn::U32 => "u32",
            TypeAnn::U64 => "u64",
            TypeAnn::U128 => "u128",
            TypeAnn::F64 => "f64",
            TypeAnn::F32 => "f32",
            TypeAnn::F16 => "f16",
            TypeAnn::F8 => "f8",
            TypeAnn::Str => "str",
            TypeAnn::Bool => "bool",
            TypeAnn::BigInt => "bigint",
            TypeAnn::Array => "array",
            TypeAnn::Dict => "dict",
            TypeAnn::Fn => "fn",
            TypeAnn::Named(n) => n,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
    BitNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogOp {
    And,
    Or,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    NotIn,
}

#[derive(Clone, Debug)]
pub enum Literal {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Big(Rc<BigInt>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}