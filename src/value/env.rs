use super::model::Value;
use crate::ast::{BinOp, TypeAnn};
use crate::sym::Sym;
use crate::fast_hash::FxHashMap;
use std::cell::RefCell;
use std::rc::Rc;
use super::types::coerce_value;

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
    pub function_scope: bool,
}

impl Env {
    pub fn new_root() -> Env {
        Env(Rc::new(RefCell::new(Scope {
            vars: Vars::Map(FxHashMap::default()),
            parent: None,
            frozen: true,
            function_scope: false,
        })))
    }
    
    pub fn child(&self) -> Env {
        Env(Rc::new(RefCell::new(Scope {
            vars: Vars::new_inline(),
            parent: Some(self.clone()),
            frozen: false,
            function_scope: false,
        })))
    }

    pub fn function_child(&self) -> Env {
        Env(Rc::new(RefCell::new(Scope {
            vars: Vars::new_inline(),
            parent: Some(self.clone()),
            frozen: false,
            function_scope: true,
        })))
    }

    #[inline]
    pub fn get_param_slot(&self, index: usize, name: Sym) -> Option<Value> {
        let s = self.0.borrow();
        if let Vars::Inline(v) = &s.vars {
            if index < v.len {
                if let Some((k, b)) = &v.inline[index] {
                    if *k == name {
                        return Some(b.value.clone());
                    }
                }
            }
        }
        None
    }

    pub fn is_unique(&self) -> bool {
        Rc::strong_count(&self.0) == 1
    }

    pub fn reset_as_function_child(&self, parent: &Env) {
        let mut s = self.0.borrow_mut();
        s.vars.clear();
        s.parent = Some(parent.clone());
        s.frozen = false;
        s.function_scope = true;
    }

    #[inline]
    pub fn get(&self, name: Sym) -> Option<Value> {
        let s = self.0.borrow();
        if let Some(b) = s.vars.get(name) {
            return Some(b.value.clone());
        }
        match s.parent.as_ref() {
            Some(parent) => parent.get(name),
            None => None,
        }
    }

    #[inline]
    pub fn define_untyped(&self, name: Sym, value: Value) {
        self.0.borrow_mut().vars.insert(name, Binding { value, ty: None });
    }

    pub fn define_raw(&self, name: Sym, binding: Binding) {
        self.0.borrow_mut().vars.insert(name, binding);
    }

    pub fn take_binding(&self, name: Sym) -> Option<Binding> {
        self.0.borrow_mut().vars.remove(name)
    }

    pub fn snapshot(&self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        self.0.borrow().vars.for_each(|k, b| {
            out.push((k.as_str().to_string(), b.value.clone()));
        });
        out
    }

    pub fn names(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.0.borrow().vars.for_each(|k, _| {
            out.push(k.as_str().to_string());
        });
        out
    }

    #[inline]
    pub fn define(&self, name: Sym, value: Value, ty: Option<TypeAnn>) -> Result<(), String> {
        let value = match &ty {
            Some(t) => coerce_value(value, t).map_err(|e| format!("{} for variable '{}'", e, name))?,
            None => value,
        };
        self.0.borrow_mut().vars.insert(name, Binding { value, ty });
        Ok(())
    }

    #[inline]
    pub fn try_compound_int(&self, name: Sym, op: BinOp, rhs: i64) -> Option<()> {
        fn apply(op: BinOp, a: i64, b: i64) -> Option<i64> {
            match op {
                BinOp::Add => a.checked_add(b),
                BinOp::Sub => a.checked_sub(b),
                BinOp::Mul => a.checked_mul(b),
                _ => None,
            }
        }
        let is_function = {
            let mut s = self.0.borrow_mut();
            if !s.frozen {
                if let Some(b) = s.vars.get_mut(name) {
                    if b.ty.is_none() {
                        if let Value::Int(a) = b.value {
                            if let Some(v) = apply(op, a, rhs) {
                                b.value = Value::Int(v);
                                return Some(());
                            }
                        }
                    }
                    return None;
                }
            }
            s.function_scope
        };
        if is_function {
            let mut cur = self.0.borrow().parent.clone();
            while let Some(env) = cur {
                let next;
                {
                    let mut s = env.0.borrow_mut();
                    if !s.function_scope || s.frozen {
                        break;
                    }
                    if let Some(b) = s.vars.get_mut(name) {
                        if b.ty.is_none() {
                            if let Value::Int(a) = b.value {
                                if let Some(v) = apply(op, a, rhs) {
                                    b.value = Value::Int(v);
                                    return Some(());
                                }
                            }
                        }
                        return None;
                    }
                    next = s.parent.clone();
                }
                cur = next;
            }
        }
        None
    }

    pub fn assign(&self, name: Sym, value: Value, ty_override: Option<&TypeAnn>) -> Result<(), String> {
        let is_function = {
            let mut s = self.0.borrow_mut();
            if !s.frozen {
                if let Some(b) = s.vars.get_mut(name) {
                    return assign_binding(b, name, value, ty_override);
                }
            }
            s.function_scope
        };
        if is_function {
            let mut cur = self.0.borrow().parent.clone();
            while let Some(env) = cur {
                let next;
                {
                    let mut s = env.0.borrow_mut();
                    if !s.function_scope || s.frozen {
                        break;
                    }
                    if let Some(b) = s.vars.get_mut(name) {
                        match assign_binding(b, name, value.clone(), ty_override) {
                            Ok(()) => return Ok(()),
                            Err(_) => break,
                        }
                    }
                    next = s.parent.clone();
                }
                cur = next;
            }
        }
        match ty_override {
            Some(t) => self.define(name, value, Some(t.clone())),
            None => self.define(name, value, None),
        }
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

    fn insert(&mut self, name: Sym, binding: Binding) {
        match self {
            Vars::Inline(v) => {
                v.insert(name, binding);
                let promote = v.extra.len() > INLINE_EXTRA_LIMIT;
                if promote {
                    let old = std::mem::replace(self, Vars::Map(FxHashMap::default()));
                    if let Vars::Map(map) = self {
                        if let Vars::Inline(old) = old {
                            old.for_each(|k, b| {
                                map.insert(k, b.clone());
                            });
                        }
                    }
                }
            }
            Vars::Map(m) => {
                m.insert(name, binding);
            }
        }
    }

    fn remove(&mut self, name: Sym) -> Option<Binding> {
        match self {
            Vars::Inline(v) => v.remove(name),
            Vars::Map(m) => m.remove(&name),
        }
    }

    fn for_each(&self, mut f: impl FnMut(Sym, &Binding)) {
        match self {
            Vars::Inline(v) => v.for_each(f),
            Vars::Map(m) => {
                for (k, b) in m {
                    f(*k, b);
                }
            }
        }
    }

    fn clear(&mut self) {
        match self {
            Vars::Inline(v) => v.clear(),
            Vars::Map(m) => m.clear(),
        }
    }
}

fn assign_binding(
    binding: &mut Binding,
    name: Sym,
    value: Value,
    ty_override: Option<&TypeAnn>,
) -> Result<(), String> {
    if let Some(t) = ty_override {
        let new_value = coerce_value(value, t).map_err(|e| format!("{} for variable '{}'", e, name))?;
        binding.ty = Some(t.clone());
        binding.value = new_value;
        return Ok(());
    }
    match &binding.ty {
        Some(t) => {
            let new_value = coerce_value(value, t).map_err(|e| format!("{} for variable '{}'", e, name))?;
            binding.value = new_value;
        }
        None => binding.value = value,
    }
    Ok(())
}