//! ast
use crate::bigint::BigInt;
use crate::sym::Sym;
use std::collections::HashMap;
use std::rc::Rc;

pub const NO_PARAM_SLOT: u16 = u16::MAX;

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

#[derive(Clone, Debug)]
pub enum Pattern {
    Wildcard,
    Type(TypeAnn),
    Literal(Literal),
    Str(Rc<str>),
    Or(Vec<Pattern>),
}

#[derive(Clone, Debug)]
pub enum MatchArmBody {
    Expr(Expr),
    Block(Vec<Stmt>),
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: MatchArmBody,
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

#[derive(Clone, Debug)]
pub enum StrPart {
    Lit(Rc<str>),
    Expr {
        expr: Box<Expr>,
        spec: Option<crate::format::FormatSpec>,
    },
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: Sym,
    pub ty: Option<TypeAnn>,
    pub default: Option<Expr>,
    pub variadic: bool,
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Literal(Literal),
    Str(Vec<StrPart>),
    Ident {
        name: Sym,
        slot: u16,
    },
    Array(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Logical(LogOp, Box<Expr>, Box<Expr>),
    Compare(CmpOp, Box<Expr>, Box<Expr>),
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        kwargs: Vec<(Sym, Expr)>,
        simple: bool,
    },
    /// `_` placeholder in a call argument list
    Placeholder,
    Attr {
        object: Box<Expr>,
        name: String,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Slice {
        object: Box<Expr>,
        start: Option<Box<Expr>>,
        stop: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    Lambda(Rc<FunctionDef>),
    MatchTest {
        subject: Box<Expr>,
        pattern: Pattern,
    },
    Match {
        subject: Box<Expr>,
        arms: Vec<MatchArm>,
        int_dispatch: Option<HashMap<i64, usize>>,
    },
    ListComp {
        targets: Vec<Target>,
        iter: Box<Expr>,
        body: Box<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Option<Box<Expr>>,
    },
}

#[derive(Clone, Debug)]
pub enum Target {
    Name { name: Sym, ty: Option<TypeAnn> },
    Index { object: Expr, index: Expr },
    Attr { object: Expr, name: String },
}

#[derive(Clone, Debug)]
pub enum Rhs {
    Single(Expr),
    List(Vec<Expr>),
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Import {
        path: Vec<String>,
        alias: Option<String>,
    },
    Assign {
        targets: Vec<Target>,
        op: AssignOp,
        rhs: Rhs,
    },
    Expr(Expr),
    If {
        branches: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
    },
    Unless {
        cond: Expr,
        body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    For {
        targets: Vec<Target>,
        iter: Expr,
        body: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    FnDecl(Rc<FunctionDef>),
    ClassDecl {
        name: String,
        parent: Option<Expr>,
        body: Vec<Stmt>,
    },
    Try {
        body: Vec<Stmt>,
        catch: Option<(Option<String>, Vec<Stmt>)>,
        finally_body: Option<Vec<Stmt>>,
    },
    Return(Option<Expr>, usize),
    Break(usize),
    Continue(usize),
}

#[derive(Clone, Debug)]
pub struct FunctionDef {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Vec<TypeAnn>,
    pub body: Vec<Stmt>,
}
