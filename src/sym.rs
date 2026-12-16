//! interned identifiers; variable names become small copyable integer symbols, so scope lookups compare integers and never allocate strings

use crate::fast_hash::FxHashMap;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Sym(u32);

struct Interner {
    map: FxHashMap<&'static str, Sym>,
    names: Vec<&'static str>,
}

thread_local! {
    static INTERNER: RefCell<Interner> = RefCell::new(Interner {
        map: FxHashMap::default(),
        names: Vec::new(),
    });
}

impl Sym {
    #[inline]
    pub fn new(name: &str) -> Sym {
        INTERNER.with(|cell| {
            let mut interner = cell.borrow_mut();
            if let Some(&sym) = interner.map.get(name) {
                return sym;
            }
            // identifiers live for the whole interpreter process
            let leaked: &'static str = Box::leak(name.to_string().into_boxed_str());
            let sym = Sym(interner.names.len() as u32);
            interner.names.push(leaked);
            interner.map.insert(leaked, sym);
            sym
        })
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        INTERNER.with(|cell| cell.borrow().names[self.0 as usize])
    }
}

impl std::fmt::Display for Sym {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
