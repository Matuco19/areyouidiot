use super::{ExecResult, Runtime};
use crate::ast::*;
use crate::fastvm::{FastCode, Op};
use crate::value::*;
use std::rc::Rc;

impl Runtime {
    pub(super) fn run_fast(
        &mut self,
        f: &Rc<Function>,
        fast: &FastCode,
        locals: &mut [Value],
        base: usize,
    ) -> ExecResult<Value> {
        let ops = &fast.ops;
        let mut pc = 0usize;
        loop {
            let ins = &ops[pc];
            pc += 1;
            let line = ins.line as usize;
            match &ins.op {
                Op::Const(v) => self.vm_stack.push(v.clone()),
                Op::LoadParam(i) => self.vm_stack.push(locals[*i as usize].clone()),
                Op::LoadGlobal(name) => match f.closure.get(*name) {
                    Some(v) => self.vm_stack.push(v),
                    None => {
                        return Err(
                            self.fail_at(line, format!("undefined variable '{}'", name.as_str()))
                        )
                    }
                },
                Op::Pop => {
                    self.vm_stack.pop();
                }
                Op::Jump(target) => pc = *target,
                Op::JumpIfFalse(target) => {
                    let v = self.vm_stack.pop().unwrap();
                    if !v.truthy() {
                        pc = *target;
                    }
                }
                Op::JumpIfFalseKeep(target) => {
                    if !self.vm_stack.last().unwrap().truthy() {
                        pc = *target;
                    } else {
                        self.vm_stack.pop();
                    }
                }
                Op::JumpIfTrueKeep(target) => {
                    if self.vm_stack.last().unwrap().truthy() {
                        pc = *target;
                    } else {
                        self.vm_stack.pop();
                    }
                }
                Op::Unary(op) => {
                    let v = self.vm_stack.pop().unwrap();
                    let r = self.apply_unop(*op, v, line)?;
                    self.vm_stack.push(r);
                }
                Op::Binary(op) => {
                    let rv = self.vm_stack.pop().unwrap();
                    let lv = self.vm_stack.pop().unwrap();
                    if let (Value::Int(a), Value::Int(b)) = (&lv, &rv) {
                        let fast = match op {
                            BinOp::Add => a.checked_add(*b),
                            BinOp::Sub => a.checked_sub(*b),
                            BinOp::Mul => a.checked_mul(*b),
                            _ => None,
                        };
                        if let Some(v) = fast {
                            self.vm_stack.push(Value::Int(v));
                            continue;
                        }
                    }
                    let r = self.apply_binop(*op, lv, rv, line)?;
                    self.vm_stack.push(r);
                }
                Op::Compare(op) => {
                    let rv = self.vm_stack.pop().unwrap();
                    let lv = self.vm_stack.pop().unwrap();
                    let result = self.compare_op(*op, &lv, &rv, line)?;
                    self.vm_stack.push(Value::Bool(result));
                }
                Op::BinarySlotInt { slot, imm, op } => {
                    if let Value::Int(a) = &locals[*slot as usize] {
                        let fast = match op {
                            BinOp::Add => a.checked_add(*imm),
                            BinOp::Sub => a.checked_sub(*imm),
                            BinOp::Mul => a.checked_mul(*imm),
                            _ => None,
                        };
                        if let Some(v) = fast {
                            self.vm_stack.push(Value::Int(v));
                            continue;
                        }
                    }
                    let lv = locals[*slot as usize].clone();
                    let rv = Value::Int(*imm);
                    let r = self.apply_binop(*op, lv, rv, line)?;
                    self.vm_stack.push(r);
                }
                Op::CompareSlotInt { slot, imm, op } => {
                    if let Value::Int(a) = &locals[*slot as usize] {
                        let direct = match op {
                            CmpOp::Eq => Some(a == imm),
                            CmpOp::Ne => Some(a != imm),
                            CmpOp::Lt => Some(a < imm),
                            CmpOp::Le => Some(a <= imm),
                            CmpOp::Gt => Some(a > imm),
                            CmpOp::Ge => Some(a >= imm),
                            _ => None,
                        };
                        if let Some(result) = direct {
                            self.vm_stack.push(Value::Bool(result));
                            continue;
                        }
                    }
                    let lv = locals[*slot as usize].clone();
                    let rv = Value::Int(*imm);
                    let result = self.compare_op(*op, &lv, &rv, line)?;
                    self.vm_stack.push(Value::Bool(result));
                }
                Op::JumpIfFalseSlotInt {
                    slot,
                    imm,
                    op,
                    target,
                } => {
                    let cond = match &locals[*slot as usize] {
                        Value::Int(a) => match op {
                            CmpOp::Eq => Some(a == imm),
                            CmpOp::Ne => Some(a != imm),
                            CmpOp::Lt => Some(a < imm),
                            CmpOp::Le => Some(a <= imm),
                            CmpOp::Gt => Some(a > imm),
                            CmpOp::Ge => Some(a >= imm),
                            _ => None,
                        },
                        _ => None,
                    };
                    let cond = match cond {
                        Some(c) => c,
                        None => {
                            let lv = locals[*slot as usize].clone();
                            self.compare_op(*op, &lv, &Value::Int(*imm), line)?
                        }
                    };
                    if !cond {
                        pc = *target;
                    }
                }
                Op::ReturnParam(slot) => {
                    let v = locals[*slot as usize].clone();
                    self.vm_stack.truncate(base);
                    return Ok(v);
                }
                Op::StoreParam(slot) => {
                    let mut value = self.vm_stack.pop().unwrap();
                    if let Some(Some(ty)) = fast.param_types.get(*slot as usize) {
                        if !matches!((ty, &value), (TypeAnn::I64, Value::Int(_))) {
                            let name = &f.def.params[*slot as usize].name;
                            value = coerce_value(value, ty).map_err(|e| {
                                self.fail_at(
                                    line,
                                    format!("{} for variable '{}'", e, name.as_str()),
                                )
                            })?;
                        }
                    }
                    locals[*slot as usize] = value;
                }
                Op::Call(argc) => {
                    let argc = *argc as usize;
                    let callee = self.vm_stack.remove(self.vm_stack.len() - argc - 1);
                    let result = self.call_with_stack_args(callee, argc, line)?;
                    self.vm_stack.push(result);
                }
                Op::CallGlobal { name, argc } => {
                    let callee = match f.closure.get(*name) {
                        Some(v) => v,
                        None => {
                            return Err(self
                                .fail_at(line, format!("undefined variable '{}'", name.as_str())))
                        }
                    };
                    let result = self.call_with_stack_args(callee, *argc as usize, line)?;
                    self.vm_stack.push(result);
                }
                Op::Return => {
                    let v = self.vm_stack.pop().unwrap_or(Value::Null);
                    self.vm_stack.truncate(base);
                    return Ok(v);
                }
                Op::MatchTest(pattern) => {
                    let v = self.vm_stack.pop().unwrap();
                    let result = pattern_matches(&v, pattern);
                    self.vm_stack.push(Value::Bool(result));
                }
            }
        }
    }

    pub(super) fn exec_fast(
        &mut self,
        f: &Rc<Function>,
        fast: &FastCode,
        locals: &mut [Value],
    ) -> ExecResult<Value> {
        let base = self.vm_stack.len();
        let result = self.run_fast(f, fast, locals, base);
        if result.is_err() {
            self.vm_stack.truncate(base);
        }
        result
    }

    #[inline]
    pub(super) fn call_fast_with_locals(
        &mut self,
        f: &Rc<Function>,
        fast: &FastCode,
        locals: &mut [Value],
        line: usize,
    ) -> ExecResult<Value> {
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(
                line,
                format!("maximum recursion depth ({}) exceeded", self.max_call_depth),
            ));
        }
        self.call_depth += 1;
        let body = self.exec_fast(f, fast, locals);
        self.call_depth -= 1;
        match body {
            Ok(value) => self.check_return_value(&f.def, value, line),
            Err(e) => Err(e),
        }
    }

    #[inline]
    pub(super) fn call_with_stack_args(
        &mut self,
        callee: Value,
        argc: usize,
        line: usize,
    ) -> ExecResult<Value> {
        if argc <= 4 {
            let mut args: [Value; 4] = [Value::Null, Value::Null, Value::Null, Value::Null];
            for i in (0..argc).rev() {
                args[i] = self.vm_stack.pop().unwrap();
            }
            match callee {
                Value::Function(func) => {
                    if let Some(fast) = &func.fast {
                        if fast.simple_params && argc == func.def.params.len() {
                            return self.call_fast_with_locals(
                                &func,
                                fast,
                                &mut args[..argc],
                                line,
                            );
                        }
                    }
                    self.dispatch_call(Value::Function(func), &args[..argc], line)
                }
                other => self.dispatch_call(other, &args[..argc], line),
            }
        } else {
            let mut vals = vec![Value::Null; argc];
            for i in (0..argc).rev() {
                vals[i] = self.vm_stack.pop().unwrap();
            }
            self.dispatch_call(callee, &vals, line)
        }
    }
}
