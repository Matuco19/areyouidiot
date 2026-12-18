//! extreme wip here
use crate::ast::*;
use crate::sym::Sym;
use crate::value::Value;

#[derive(Clone)]
pub enum Op {
    Const(Value),
    LoadParam(u16),
    LoadGlobal(Sym),
    Pop,
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    Unary(UnOp),
    Binary(BinOp),
    Compare(CmpOp),
    BinarySlotInt { slot: u16, imm: i64, op: BinOp },
    CompareSlotInt { slot: u16, imm: i64, op: CmpOp },
    JumpIfFalseSlotInt { slot: u16, imm: i64, op: CmpOp, target: usize },
    ReturnParam(u16),
    StoreParam(u16),
    Call(u16),
    CallGlobal { name: Sym, argc: u16 },
    Return,
}

#[derive(Clone)]
pub struct Ins {
    pub op: Op,
    pub line: u32,
}

pub struct FastCode {
    pub ops: Vec<Ins>,
    pub param_types: Vec<Option<TypeAnn>>,
    pub simple_params: bool,
}