use super::{ExecResult, Runtime, Signal};
use crate::ast::*;
use crate::fastvm::FastCode;
use crate::sym::Sym;
use crate::value::*;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

impl Runtime {
    pub(super) fn check_return_value(
        &self,
        def: &FunctionDef,
        value: Value,
        line: usize,
    ) -> ExecResult<Value> {
        if def.ret.is_empty() {
            return Ok(value);
        }
        if def.ret.len() == 1 {
            if matches!((&def.ret[0], &value), (TypeAnn::I64, Value::Int(_))) {
                return Ok(value);
            }
            return coerce_value(value, &def.ret[0])
                .map_err(|e| self.fail_at(line, format!("return value of '{}': {}", def.name, e)));
        }
        for ty in &def.ret {
            if value_matches_type(&value, ty) {
                return Ok(value);
            }
        }
        for ty in &def.ret {
            if let Ok(v) = coerce_value(value.clone(), ty) {
                return Ok(v);
            }
        }
        let names: Vec<&str> = def.ret.iter().map(|t| t.name()).collect();
        Err(self.fail_at(
            line,
            format!(
                "return value of '{}': expected one of [{}], got '{}'",
                def.name,
                names.join(", "),
                value.type_name()
            ),
        ))
    }

    #[inline]
    pub(super) fn take_scope(&mut self, parent: &Env) -> Env {
        match self.scope_pool.pop() {
            Some(env) => {
                env.reset_as_function_child(parent);
                env
            }
            None => parent.function_child(),
        }
    }

    pub(super) fn call_fast_function(
        &mut self,
        f: &Rc<Function>,
        fast: &Rc<FastCode>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: &[Value],
        line: usize,
    ) -> ExecResult<Value> {
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(
                line,
                format!("maximum recursion depth ({}) exceeded", self.max_call_depth),
            ));
        }
        let def = &f.def;
        let offset = usize::from(bound_self.is_some());
        let total = args.len() + offset;
        if total > def.params.len() {
            return Err(self.fail_at(
                line,
                format!(
                    "function '{}' takes at most {} argument(s), got {}",
                    def.name,
                    def.params.len(),
                    total
                ),
            ));
        }
        let mut locals: [Value; 4] = [Value::Null, Value::Null, Value::Null, Value::Null];
        let count = def.params.len();
        if fast.simple_params && bound_self.is_none() && args.len() == count {
            for (i, arg) in args.iter().enumerate() {
                locals[i] = arg.clone();
            }
        } else {
            for (i, param) in def.params.iter().enumerate() {
                let mut value = if i == 0 && offset == 1 {
                    Value::Instance(bound_self.as_ref().unwrap().clone())
                } else if i >= offset && i - offset < args.len() {
                    args[i - offset].clone()
                } else if let Some(default) = &param.default {
                    self.eval_expr(default, &f.closure)?
                } else {
                    return Err(self.fail_at(
                        line,
                        format!("function '{}' missing argument '{}'", def.name, param.name),
                    ));
                };
                if let Some(ty) = &param.ty {
                    let already_ok = matches!((ty, &value), (TypeAnn::I64, Value::Int(_)));
                    if !already_ok {
                        value = coerce_value(value, ty).map_err(|e| {
                            self.fail_at(line, format!("in call to '{}': {}", def.name, e))
                        })?;
                    }
                }
                locals[i] = value;
            }
        }
        self.call_depth += 1;
        let body = self.exec_fast(f, fast, &mut locals[..count]);
        self.call_depth -= 1;
        match body {
            Ok(value) => self.check_return_value(def, value, line),
            Err(e) => Err(e),
        }
    }

    pub fn call_value(
        &mut self,
        callee: Value,
        args: Vec<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        match callee {
            Value::Function(f) => self.call_function_slice(&f, None, &args, line),
            Value::BoundMethod { function, instance } => {
                self.call_function_slice(&function, Some(instance), &args, line)
            }
            Value::NativeFn { func, .. } => {
                self.call_lines.push(line);
                let r = func(self, args);
                self.call_lines.pop();
                r
            }
            Value::BoundNative { receiver, name } => {
                self.call_method_value(&receiver, &name, args, line)
            }
            Value::Class(c) => self.instantiate(&c, args, line),
            Value::Partial(p) => {
                let slots = args.into_iter().map(PartialArg::Value).collect();
                self.call_partial(&p, slots, Vec::new(), line)
            }
            other => Err(self.fail_at(
                line,
                format!("'{}' object is not callable", other.type_name()),
            )),
        }
    }

    pub(super) fn dispatch_call_kw(
        &mut self,
        callee: Value,
        pos: &[Value],
        kw: &[(Sym, Value)],
        line: usize,
    ) -> ExecResult<Value> {
        if kw.is_empty() {
            return self.dispatch_call(callee, pos, line);
        }
        match callee {
            Value::Function(func) => self.call_function_kw(&func, None, pos, kw, line),
            Value::BoundMethod { function, instance } => {
                self.call_function_kw(&function, Some(instance), pos, kw, line)
            }
            Value::Class(c) => self.instantiate_kw(&c, pos, kw, line),
            Value::Partial(p) => {
                let slots = pos.iter().cloned().map(PartialArg::Value).collect();
                let kws = kw
                    .iter()
                    .map(|(n, v)| (*n, PartialArg::Value(v.clone())))
                    .collect();
                self.call_partial(&p, slots, kws, line)
            }
            Value::NativeFn { name, .. } => Err(self.fail_at(
                line,
                format!(
                    "built-in function '{}' does not accept keyword arguments",
                    name
                ),
            )),
            Value::BoundNative { receiver, name } => Err(self.fail_at(
                line,
                format!(
                    "'{}' object method '{}' does not accept keyword arguments",
                    receiver.type_name(),
                    name
                ),
            )),
            other => Err(self.fail_at(
                line,
                format!("'{}' object is not callable", other.type_name()),
            )),
        }
    }

    pub(super) fn dispatch_call(
        &mut self,
        callee: Value,
        args: &[Value],
        line: usize,
    ) -> ExecResult<Value> {
        match callee {
            Value::Function(func) => self.call_function_slice(&func, None, args, line),
            Value::Partial(p) => {
                let slots = args.iter().cloned().map(PartialArg::Value).collect();
                self.call_partial(&p, slots, Vec::new(), line)
            }
            Value::BoundMethod { function, instance } => {
                self.call_function_slice(&function, Some(instance), args, line)
            }
            Value::NativeFn { func, .. } => {
                self.call_lines.push(line);
                let r = func(self, args.to_vec());
                self.call_lines.pop();
                r
            }
            Value::BoundNative { receiver, name } => {
                self.call_method_value(&receiver, &name, args.to_vec(), line)
            }
            Value::Class(c) => self.instantiate(&c, args.to_vec(), line),
            other => Err(self.fail_at(
                line,
                format!("'{}' object is not callable", other.type_name()),
            )),
        }
    }

    #[inline]
    pub(super) fn call_function(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: Vec<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        self.call_function_slice(f, bound_self, &args, line)
    }

    #[inline]
    pub(super) fn compare_op(
        &self,
        op: CmpOp,
        lv: &Value,
        rv: &Value,
        line: usize,
    ) -> ExecResult<bool> {
        if let (Value::Int(a), Value::Int(b)) = (lv, rv) {
            match op {
                CmpOp::Eq => return Ok(a == b),
                CmpOp::Ne => return Ok(a != b),
                CmpOp::Lt => return Ok(a < b),
                CmpOp::Le => return Ok(a <= b),
                CmpOp::Gt => return Ok(a > b),
                CmpOp::Ge => return Ok(a >= b),
                _ => {}
            }
        }
        match op {
            CmpOp::Eq => Ok(values_equal(lv, rv)),
            CmpOp::Ne => Ok(!values_equal(lv, rv)),
            CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => {
                let ord = compare_values(lv, rv).map_err(|e| self.fail_at(line, e))?;
                Ok(match op {
                    CmpOp::Lt => ord == Ordering::Less,
                    CmpOp::Le => ord != Ordering::Greater,
                    CmpOp::Gt => ord == Ordering::Greater,
                    CmpOp::Ge => ord != Ordering::Less,
                    _ => unreachable!(),
                })
            }
            CmpOp::In => contains_value(rv, lv).map_err(|e| self.fail_at(line, e)),
            CmpOp::NotIn => contains_value(rv, lv)
                .map(|v| !v)
                .map_err(|e| self.fail_at(line, e)),
        }
    }

    pub(super) fn call_function_body(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: &[Value],
        offset: usize,
        call_env: &Env,
        line: usize,
    ) -> ExecResult<Value> {
        let def = &f.def;
        let has_var = def.params.last().is_some_and(|p| p.variadic);
        let fixed_count = def.params.len() - usize::from(has_var);
        let user_fixed = fixed_count.saturating_sub(offset);
        for (i, param) in def.params.iter().enumerate() {
            let value = if i == 0 && offset == 1 {
                Value::Instance(bound_self.as_ref().unwrap().clone())
            } else if param.variadic {
                let extra: Vec<Value> = if args.len() > user_fixed {
                    args[user_fixed..].to_vec()
                } else {
                    Vec::new()
                };
                Value::array(extra)
            } else if i >= offset && i - offset < args.len() {
                args[i - offset].clone()
            } else if let Some(default) = &param.default {
                self.eval_expr(default, &f.closure)?
            } else {
                return Err(self.fail_at(
                    line,
                    format!("function '{}' missing argument '{}'", def.name, param.name),
                ));
            };
            if param.variadic {
                if let Some(ty) = &param.ty {
                    if let Value::Array(arr) = &value {
                        let mut items = arr.borrow_mut();
                        for slot in items.iter_mut() {
                            if !matches!((ty, &*slot), (TypeAnn::I64, Value::Int(_))) {
                                let old = std::mem::replace(slot, Value::Null);
                                *slot = coerce_value(old, ty).map_err(|e| {
                                    self.fail_at(
                                        line,
                                        format!(
                                            "in call to '{}': {} for variable '{}'",
                                            def.name,
                                            e,
                                            param.name.as_str()
                                        ),
                                    )
                                })?;
                            }
                        }
                    }
                }
                call_env.define_untyped(param.name, value);
            } else {
                match &param.ty {
                    Some(ty) => call_env
                        .define(param.name, value, Some(ty.clone()))
                        .map_err(|e| {
                            self.fail_at(line, format!("in call to '{}': {}", def.name, e))
                        })?,
                    None => call_env.define_untyped(param.name, value),
                }
            }
        }
        self.run_function_body(f, call_env, line)
    }

    pub(super) fn call_function_inner(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: &[Value],
        line: usize,
    ) -> ExecResult<Value> {
        let def = &f.def;
        let offset = usize::from(bound_self.is_some());
        let total = args.len() + offset;
        let has_var = def.params.last().is_some_and(|p| p.variadic);
        if !has_var && total > def.params.len() {
            return Err(self.fail_at(
                line,
                format!(
                    "function '{}' takes at most {} argument(s), got {}",
                    def.name,
                    def.params.len(),
                    total
                ),
            ));
        }
        let call_env = self.take_scope(&f.closure);
        let result = self.call_function_body(f, bound_self, args, offset, &call_env, line);
        if call_env.is_unique() {
            self.scope_pool.push(call_env);
        }
        result
    }

    #[inline]
    pub(super) fn call_function_slice(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        args: &[Value],
        line: usize,
    ) -> ExecResult<Value> {
        if let Some(fast) = &f.fast {
            return self.call_fast_function(f, fast, bound_self, args, line);
        }
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(
                line,
                format!("maximum recursion depth ({}) exceeded", self.max_call_depth),
            ));
        }
        self.call_depth += 1;
        let saved_loop = std::mem::replace(&mut self.loop_depth, 0);
        self.fn_depth += 1;
        let result = self.call_function_inner(f, bound_self, args, line);
        self.fn_depth -= 1;
        self.loop_depth = saved_loop;
        self.call_depth -= 1;
        result
    }

    fn partial_callee_info(callee: &Value) -> Option<(Vec<Sym>, Option<usize>)> {
        fn info_from_params(params: &[Param], skip: usize) -> (Vec<Sym>, Option<usize>) {
            let names = params.iter().skip(skip).map(|p| p.name).collect();
            let variadic = params
                .iter()
                .position(|p| p.variadic)
                .and_then(|i| i.checked_sub(skip));
            (names, variadic)
        }
        match callee {
            Value::Function(f) => Some(info_from_params(&f.def.params, 0)),
            Value::BoundMethod { function, .. } => Some(info_from_params(&function.def.params, 1)),
            Value::Class(c) => match c.find_method("init") {
                Some(init) => Some(info_from_params(&init.def.params, 1)),
                None => Some((Vec::new(), None)),
            },
            _ => None,
        }
    }

    fn callee_label(callee: &Value) -> String {
        match callee {
            Value::Function(f) => format!("function '{}'", f.def.name),
            Value::BoundMethod { function, .. } => format!("method '{}'", function.def.name),
            Value::Class(c) => format!("class '{}'", c.name),
            Value::Partial(_) => "partial function".to_string(),
            other => format!("'{}' object", other.type_name()),
        }
    }

    fn merge_partial_keyword(
        &self,
        callee: &Value,
        pos: &mut Vec<PartialArg>,
        kw: &mut Vec<(Sym, PartialArg)>,
        info: &Option<(Vec<Sym>, Option<usize>)>,
        arg: (Sym, PartialArg),
        line: usize,
    ) -> ExecResult<()> {
        let (name, slot) = arg;
        if let Some(entry_idx) = kw.iter().position(|(n, _)| *n == name) {
            let state = match &kw[entry_idx].1 {
                PartialArg::Unset => 0u8,
                PartialArg::Hole => 1,
                PartialArg::Value(_) => 2,
            };
            match (state, slot) {
                (0, s) => kw[entry_idx].1 = s,
                (1, PartialArg::Value(v)) => kw[entry_idx].1 = PartialArg::Value(v),
                (1, PartialArg::Hole) => {}
                (2, PartialArg::Hole) => {}
                (2, PartialArg::Value(_)) => {
                    return Err(self.fail_at(
                        line,
                        format!("multiple values for keyword argument '{}'", name.as_str()),
                    ));
                }
                _ => {}
            }
            return Ok(());
        }
        if let Some((names, variadic)) = info {
            let Some(idx) = names.iter().position(|n| *n == name) else {
                return Err(self.fail_at(
                    line,
                    format!(
                        "{} got an unexpected keyword argument '{}'",
                        Self::callee_label(callee),
                        name.as_str()
                    ),
                ));
            };
            if *variadic == Some(idx) {
                return Err(self.fail_at(
                    line,
                    format!(
                        "{} variadic parameter '{}' cannot be given by keyword",
                        Self::callee_label(callee),
                        name.as_str()
                    ),
                ));
            }
            if pos.len() <= idx {
                pos.resize(idx + 1, PartialArg::Unset);
            }
            let state = match &pos[idx] {
                PartialArg::Unset => 0u8,
                PartialArg::Hole => 1,
                PartialArg::Value(_) => 2,
            };
            match (state, slot) {
                (0, s) => pos[idx] = s,
                (1, PartialArg::Value(v)) => pos[idx] = PartialArg::Value(v),
                (1, PartialArg::Hole) => {}
                (2, PartialArg::Hole) => {}
                (2, PartialArg::Value(_)) => {
                    return Err(self.fail_at(
                        line,
                        format!(
                            "{} got multiple values for argument '{}'",
                            Self::callee_label(callee),
                            name.as_str()
                        ),
                    ));
                }
                _ => {}
            }
            return Ok(());
        }
        kw.push((name, slot));
        Ok(())
    }

    pub(super) fn make_partial(
        &mut self,
        callee: Value,
        pos: Vec<PartialArg>,
        kw: Vec<(Sym, PartialArg)>,
        line: usize,
    ) -> ExecResult<Value> {
        if let Value::Partial(p) = callee {
            return self.call_partial(&p, pos, kw, line);
        }
        let info = Self::partial_callee_info(&callee);
        let mut slots = pos;
        let mut extra_kw: Vec<(Sym, PartialArg)> = Vec::new();
        for (name, slot) in kw {
            self.merge_partial_keyword(
                &callee,
                &mut slots,
                &mut extra_kw,
                &info,
                (name, slot),
                line,
            )?;
        }
        Ok(Value::Partial(Rc::new(Partial {
            callee,
            pos: slots,
            kw: extra_kw,
        })))
    }

    #[inline]
    fn run_function_body(
        &mut self,
        f: &Rc<Function>,
        call_env: &Env,
        line: usize,
    ) -> ExecResult<Value> {
        let def = &f.def;
        let body_result = self.exec_stmts(&def.body, call_env);
        let value = match body_result {
            Ok(()) => Value::Null,
            Err(Signal::Return(v)) => v,
            Err(Signal::Break) => return Err(self.fail_at(line, "'break' outside loop")),
            Err(Signal::Continue) => return Err(self.fail_at(line, "'continue' outside loop")),
            Err(e) => return Err(e),
        };
        self.check_return_value(def, value, line)
    }

    #[allow(clippy::needless_range_loop)]
    fn call_partial(
        &mut self,
        p: &Partial,
        incoming_pos: Vec<PartialArg>,
        incoming_kw: Vec<(Sym, PartialArg)>,
        line: usize,
    ) -> ExecResult<Value> {
        let mut pos = p.pos.clone();
        let mut kw = p.kw.clone();
        let mut next_hole = 0usize;
        for slot in incoming_pos {
            let mut found = None;
            for i in next_hole..pos.len() {
                if matches!(pos[i], PartialArg::Hole) {
                    found = Some(i);
                    break;
                }
            }
            match found {
                Some(i) => {
                    next_hole = i + 1;
                    if let PartialArg::Value(v) = slot {
                        pos[i] = PartialArg::Value(v);
                    }
                }
                None => pos.push(slot),
            }
        }
        if !incoming_kw.is_empty() {
            let info = Self::partial_callee_info(&p.callee);
            for (name, slot) in incoming_kw {
                self.merge_partial_keyword(
                    &p.callee,
                    &mut pos,
                    &mut kw,
                    &info,
                    (name, slot),
                    line,
                )?;
            }
        }
        let has_hole = pos.iter().any(|s| matches!(s, PartialArg::Hole))
            || kw.iter().any(|(_, s)| matches!(s, PartialArg::Hole));
        if has_hole {
            return Ok(Value::Partial(Rc::new(Partial {
                callee: p.callee.clone(),
                pos,
                kw,
            })));
        }
        while matches!(pos.last(), Some(PartialArg::Unset)) {
            pos.pop();
        }
        let has_internal_unset = pos.iter().any(|s| matches!(s, PartialArg::Unset));
        let mut kws: Vec<(Sym, Value)> = Vec::new();
        for (name, slot) in kw {
            if let PartialArg::Value(v) = slot {
                kws.push((name, v));
            }
        }
        let mut vals: Vec<Value> = Vec::with_capacity(pos.len());
        if !has_internal_unset {
            for slot in pos {
                if let PartialArg::Value(v) = slot {
                    vals.push(v);
                }
            }
        } else {
            let Some((names, _)) = Self::partial_callee_info(&p.callee) else {
                return Err(self.fail_at(line, "cannot bind partial function arguments"));
            };
            let mut prefix_open = true;
            for (i, slot) in pos.into_iter().enumerate() {
                match slot {
                    PartialArg::Unset => prefix_open = false,
                    PartialArg::Hole => {}
                    PartialArg::Value(v) => {
                        if prefix_open {
                            vals.push(v);
                        } else if let Some(name) = names.get(i) {
                            kws.push((*name, v));
                        } else {
                            return Err(
                                self.fail_at(line, "cannot bind partial function arguments")
                            );
                        }
                    }
                }
            }
        }
        if kws.is_empty() {
            self.call_value(p.callee.clone(), vals, line)
        } else {
            self.dispatch_call_kw(p.callee.clone(), &vals, &kws, line)
        }
    }

    pub(super) fn call_function_kw(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        pos: &[Value],
        kw: &[(Sym, Value)],
        line: usize,
    ) -> ExecResult<Value> {
        if kw.is_empty() {
            return self.call_function_slice(f, bound_self, pos, line);
        }
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(
                line,
                format!("maximum recursion depth ({}) exceeded", self.max_call_depth),
            ));
        }
        self.call_depth += 1;
        let saved_loop = std::mem::replace(&mut self.loop_depth, 0);
        self.fn_depth += 1;
        let call_env = self.take_scope(&f.closure);
        let result = self.call_function_body_kw(f, bound_self, pos, kw, &call_env, line);
        if call_env.is_unique() {
            self.scope_pool.push(call_env);
        }
        self.fn_depth -= 1;
        self.loop_depth = saved_loop;
        self.call_depth -= 1;
        result
    }

    pub(super) fn call_function_body_kw(
        &mut self,
        f: &Rc<Function>,
        bound_self: Option<Rc<RefCell<Instance>>>,
        pos: &[Value],
        kw: &[(Sym, Value)],
        call_env: &Env,
        line: usize,
    ) -> ExecResult<Value> {
        let def = &f.def;
        let offset = usize::from(bound_self.is_some());
        let has_var = def.params.last().is_some_and(|p| p.variadic);
        let fixed_count = def.params.len() - usize::from(has_var);
        let user_fixed = fixed_count.saturating_sub(offset);
        let total = pos.len() + offset;
        if !has_var && total > def.params.len() {
            return Err(self.fail_at(
                line,
                format!(
                    "function '{}' takes at most {} argument(s), got {}",
                    def.name,
                    def.params.len(),
                    total
                ),
            ));
        }
        let mut assigned: Vec<Option<Value>> = vec![None; def.params.len()];
        if offset == 1 {
            assigned[0] = Some(Value::Instance(bound_self.as_ref().unwrap().clone()));
        }
        for (i, v) in pos.iter().take(user_fixed).enumerate() {
            assigned[offset + i] = Some(v.clone());
        }
        if has_var && pos.len() > user_fixed {
            assigned[fixed_count] = Some(Value::array(pos[user_fixed..].to_vec()));
        }
        for (name, value) in kw {
            let Some(idx) = (offset..def.params.len()).find(|&i| def.params[i].name == *name)
            else {
                return Err(self.fail_at(
                    line,
                    format!(
                        "function '{}' got an unexpected keyword argument '{}'",
                        def.name,
                        name.as_str()
                    ),
                ));
            };
            if def.params[idx].variadic {
                return Err(self.fail_at(
                    line,
                    format!(
                        "function '{}' variadic parameter '{}' cannot be given by keyword",
                        def.name,
                        name.as_str()
                    ),
                ));
            }
            if assigned[idx].is_some() {
                return Err(self.fail_at(
                    line,
                    format!(
                        "function '{}' got multiple values for argument '{}'",
                        def.name,
                        name.as_str()
                    ),
                ));
            }
            assigned[idx] = Some(value.clone());
        }
        for (i, param) in def.params.iter().enumerate() {
            let mut value = match assigned[i].take() {
                Some(v) => v,
                None if param.variadic => Value::array(Vec::new()),
                None => match &param.default {
                    Some(default) => self.eval_expr(default, &f.closure)?,
                    None => {
                        return Err(self.fail_at(
                            line,
                            format!("function '{}' missing argument '{}'", def.name, param.name),
                        ));
                    }
                },
            };
            if param.variadic {
                if let Some(ty) = &param.ty {
                    if let Value::Array(arr) = &value {
                        let mut items = arr.borrow_mut();
                        for slot in items.iter_mut() {
                            if !matches!((ty, &*slot), (TypeAnn::I64, Value::Int(_))) {
                                let old = std::mem::replace(slot, Value::Null);
                                *slot = coerce_value(old, ty).map_err(|e| {
                                    self.fail_at(
                                        line,
                                        format!(
                                            "in call to '{}': {} for variable '{}'",
                                            def.name,
                                            e,
                                            param.name.as_str()
                                        ),
                                    )
                                })?;
                            }
                        }
                    }
                }
                call_env.define_untyped(param.name, value);
            } else {
                match &param.ty {
                    Some(ty) => {
                        if !matches!((ty, &value), (TypeAnn::I64, Value::Int(_))) {
                            value = coerce_value(value, ty).map_err(|e| {
                                self.fail_at(
                                    line,
                                    format!(
                                        "in call to '{}': {} for variable '{}'",
                                        def.name,
                                        e,
                                        param.name.as_str()
                                    ),
                                )
                            })?;
                        }
                        call_env.define_untyped(param.name, value);
                    }
                    None => call_env.define_untyped(param.name, value),
                }
            }
        }

        self.run_function_body(f, call_env, line)
    }
}
