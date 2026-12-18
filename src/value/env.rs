use super::model::Value;
use crate::ast::TypeAnn;
use crate::sym::Sym;
use crate::fast_hash::FxHashMap;

#[derive(Clone)]
pub struct Binding {
    pub value: Value,
    pub ty: Option<TypeAnn>,
}

const INLINE_VARS: usize = 2;
const INLINE_EXTRA_LIMIT: usize = 12;

pub struct InlineVars {
    inline: [Option<(Sym, Binding)>; INLINE_VARS],
    len: usize,
    extra: Vec<(Sym, Binding)>,
}

pub enum Vars {
    Inline(InlineVars),
    Map(FxHashMap<Sym, Binding>),
}

impl InlineVars {
    fn new() -> InlineVars {
        InlineVars {
            inline: std::array::from_fn(|_| None),
            len: 0,
            extra: Vec::new(),
        }
    }
}