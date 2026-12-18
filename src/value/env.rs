use super::model::Value;
use crate::ast::TypeAnn;
use crate::sym::Sym;
use crate::fast_hash::FxHashMap;
use std::cell::RefCell;
use std::rc::Rc;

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

    #[inline]
    fn get(&self, name: Sym) -> Option<&Binding> {
        for slot in &self.inline[..self.len] {
            let (k, b) = slot.as_ref().unwrap();
            if *k == name {
                return Some(b);
            }
        }
        for (k, b) in &self.extra {
            if *k == name {
                return Some(b);
            }
        }
        None
    }

    #[inline]
    fn get_mut(&mut self, name: Sym) -> Option<&mut Binding> {
        for slot in &mut self.inline[..self.len] {
            let (k, b) = slot.as_mut().unwrap();
            if *k == name {
                return Some(b);
            }
        }
        for (k, b) in &mut self.extra {
            if *k == name {
                return Some(b);
            }
        }
        None
    }

    fn insert(&mut self, name: Sym, binding: Binding) {
        for slot in &mut self.inline[..self.len] {
            let (k, b) = slot.as_mut().unwrap();
            if *k == name {
                *b = binding;
                return;
            }
        }
        for (k, b) in &mut self.extra {
            if *k == name {
                *b = binding;
                return;
            }
        }
        if self.len < INLINE_VARS {
            self.inline[self.len] = Some((name, binding));
            self.len += 1;
        } else {
            self.extra.push((name, binding));
        }
    }

    fn remove(&mut self, name: Sym) -> Option<Binding> {
        for i in 0..self.len {
            if self.inline[i].as_ref().unwrap().0 == name {
                let removed = self.inline[i].take().unwrap().1;
                for j in i..self.len - 1 {
                    self.inline[j] = self.inline[j + 1].take();
                }
                self.len -= 1;
                return Some(removed);
            }
        }
        for i in 0..self.extra.len() {
            if self.extra[i].0 == name {
                return Some(self.extra.remove(i).1);
            }
        }
        None
    }

    fn for_each(&self, mut f: impl FnMut(Sym, &Binding)) {
        for slot in &self.inline[..self.len] {
            let (k, b) = slot.as_ref().unwrap();
            f(*k, b);
        }
        for (k, b) in &self.extra {
            f(*k, b);
        }
    }

    fn clear(&mut self) {
        for slot in &mut self.inline[..self.len] {
            *slot = None;
        }
        self.len = 0;
        self.extra.clear();
    }

}

#[derive(Clone)]
pub struct Env(Rc<RefCell<Scope>>);

pub struct Scope {
    pub vars: Vars,
    pub parent: Option<Env>,
    pub frozen: bool,
}

impl Env {
    pub fn new_root() -> Env {
        Env(Rc::new(RefCell::new(Scope {
            vars: Vars::Map(FxHashMap::default()),
            parent: None,
            frozen: true,
        })))
    }
    
    pub fn child(&self) -> Env {
        Env(Rc::new(RefCell::new(Scope {
            vars: Vars::new_inline(),
            parent: Some(self.clone()),
            frozen: false,
        })))
    }
}

impl Vars {
    fn new_inline() -> Vars {
        Vars::Inline(InlineVars::new())
    }

    #[inline]
    fn get(&self, name: Sym) -> Option<&Binding> {
        match self {
            Vars::Inline(v) => v.get(name),
            Vars::Map(m) => m.get(&name),
        }
    }

    #[inline]
    fn get_mut(&mut self, name: Sym) -> Option<&mut Binding> {
        match self {
            Vars::Inline(v) => v.get_mut(name),
            Vars::Map(m) => m.get_mut(&name),
        }
    }
}