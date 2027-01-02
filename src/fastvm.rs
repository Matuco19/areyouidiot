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
    BinarySlotInt {
        slot: u16,
        imm: i64,
        op: BinOp,
    },
    CompareSlotInt {
        slot: u16,
        imm: i64,
        op: CmpOp,
    },
    JumpIfFalseSlotInt {
        slot: u16,
        imm: i64,
        op: CmpOp,
        target: usize,
    },
    ReturnParam(u16),
    StoreParam(u16),
    Call(u16),
    CallGlobal {
        name: Sym,
        argc: u16,
    },
    Return,
    MatchTest(Pattern),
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

struct Compiler {
    ops: Vec<Ins>,
    params: usize,
    param_syms: Vec<Sym>,
}

impl Compiler {
    fn emit(&mut self, op: Op, line: u32) -> usize {
        let idx = self.ops.len();
        self.ops.push(Ins { op, line });
        idx
    }

    fn patch(&mut self, idx: usize, op: Op) {
        self.ops[idx].op = op;
    }

    fn expr(&mut self, expr: &Expr) -> Option<()> {
        let line = expr.line as u32;
        match &expr.kind {
            ExprKind::Literal(lit) => {
                let value = match lit {
                    Literal::Null => Value::Null,
                    Literal::Bool(b) => Value::Bool(*b),
                    Literal::Int(i) => Value::Int(*i),
                    Literal::Float(f) => Value::Float(*f),
                    Literal::Big(b) => Value::Big(b.clone()),
                };
                self.emit(Op::Const(value), line);
            }
            ExprKind::Ident { name, slot } => {
                if *slot != NO_PARAM_SLOT && (*slot as usize) < self.params {
                    self.emit(Op::LoadParam(*slot), line);
                } else {
                    self.emit(Op::LoadGlobal(*name), line);
                }
            }
            ExprKind::Unary(op, operand) => {
                self.expr(operand)?;
                self.emit(Op::Unary(*op), line);
            }
            ExprKind::Binary(op, l, r) => {
                self.expr(l)?;
                self.expr(r)?;
                self.emit(Op::Binary(*op), line);
            }
            ExprKind::Compare(op, l, r) => {
                self.expr(l)?;
                self.expr(r)?;
                self.emit(Op::Compare(*op), line);
            }
            ExprKind::Logical(op, l, r) => {
                self.expr(l)?;
                let jump = match op {
                    LogOp::And => self.emit(Op::JumpIfFalseKeep(0), line),
                    LogOp::Or => self.emit(Op::JumpIfTrueKeep(0), line),
                };
                self.expr(r)?;
                let end = self.ops.len();
                let next = match op {
                    LogOp::And => Op::JumpIfFalseKeep(end),
                    LogOp::Or => Op::JumpIfTrueKeep(end),
                };
                self.patch(jump, next);
            }
            ExprKind::MatchTest { subject, pattern } => {
                self.expr(subject)?;
                self.emit(Op::MatchTest(pattern.clone()), line);
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                self.expr(cond)?;
                let jfalse = self.emit(Op::JumpIfFalse(0), line);
                self.expr(then_expr)?;
                let jend = self.emit(Op::Jump(0), line);
                let else_start = self.ops.len();
                self.patch(jfalse, Op::JumpIfFalse(else_start));
                match else_expr {
                    Some(e) => self.expr(e)?,
                    None => {
                        self.emit(Op::Const(Value::Null), line);
                    }
                }
                let end = self.ops.len();
                self.patch(jend, Op::Jump(end));
            }
            ExprKind::Call {
                callee,
                args,
                kwargs,
                simple,
            } => {
                if !*simple || !kwargs.is_empty() || args.len() > u16::MAX as usize {
                    return None;
                }
                if let ExprKind::Ident { name, slot } = &callee.kind {
                    if *slot == NO_PARAM_SLOT || (*slot as usize) >= self.params {
                        for a in args {
                            self.expr(a)?;
                        }
                        self.emit(
                            Op::CallGlobal {
                                name: *name,
                                argc: args.len() as u16,
                            },
                            line,
                        );
                        return Some(());
                    }
                }
                self.expr(callee)?;
                for a in args {
                    self.expr(a)?;
                }
                self.emit(Op::Call(args.len() as u16), line);
            }
            ExprKind::Placeholder => return None,
            _ => return None,
        }
        Some(())
    }

    fn stmt(&mut self, stmt: &Stmt) -> Option<()> {
        match &stmt.kind {
            StmtKind::Expr(e) => {
                self.expr(e)?;
                self.emit(Op::Pop, e.line as u32);
                Some(())
            }
            StmtKind::Return(Some(e), _) => {
                self.expr(e)?;
                self.emit(Op::Return, e.line as u32);
                Some(())
            }
            StmtKind::Return(None, line) => {
                self.emit(Op::Const(Value::Null), *line as u32);
                self.emit(Op::Return, *line as u32);
                Some(())
            }
            StmtKind::While { cond, body } => {
                let start = self.ops.len();
                self.expr(cond)?;
                let jfalse = self.emit(Op::JumpIfFalse(0), cond.line as u32);
                for s in body {
                    self.stmt(s)?;
                }
                self.emit(Op::Jump(start), stmt.line as u32);
                let end = self.ops.len();
                self.patch(jfalse, Op::JumpIfFalse(end));
                Some(())
            }
            StmtKind::Assign { targets, op, rhs } => {
                if targets.len() != 1 {
                    return None;
                }
                let Target::Name { name, ty } = &targets[0] else {
                    return None;
                };
                if ty.is_some() {
                    return None;
                }
                let slot = self.param_syms.iter().position(|s| s == name)? as u16;
                let Rhs::Single(value) = rhs else { return None };
                if *op == AssignOp::Set {
                    self.expr(value)?;
                } else {
                    let bin = match op {
                        AssignOp::Add => BinOp::Add,
                        AssignOp::Sub => BinOp::Sub,
                        AssignOp::Mul => BinOp::Mul,
                        AssignOp::Div => BinOp::Div,
                        AssignOp::FloorDiv => BinOp::FloorDiv,
                        AssignOp::Mod => BinOp::Mod,
                        AssignOp::Pow => BinOp::Pow,
                        AssignOp::Set => unreachable!(),
                    };
                    self.emit(Op::LoadParam(slot), stmt.line as u32);
                    self.expr(value)?;
                    self.emit(Op::Binary(bin), stmt.line as u32);
                }
                self.emit(Op::StoreParam(slot), stmt.line as u32);
                Some(())
            }
            StmtKind::If {
                branches,
                else_body,
            } => {
                let mut end_jumps = Vec::new();
                for (cond, body) in branches {
                    self.expr(cond)?;
                    let jfalse = self.emit(Op::JumpIfFalse(0), cond.line as u32);
                    for s in body {
                        self.stmt(s)?;
                    }
                    end_jumps.push(self.emit(Op::Jump(0), stmt.line as u32));
                    let next = self.ops.len();
                    self.patch(jfalse, Op::JumpIfFalse(next));
                }
                if let Some(body) = else_body {
                    for s in body {
                        self.stmt(s)?;
                    }
                }
                let end = self.ops.len();
                for idx in end_jumps {
                    self.patch(idx, Op::Jump(end));
                }
                Some(())
            }
            StmtKind::Unless {
                cond,
                body,
                else_body,
            } => {
                self.expr(cond)?;
                let to_body = self.emit(Op::JumpIfFalse(0), cond.line as u32);
                if let Some(else_body) = else_body {
                    for s in else_body {
                        self.stmt(s)?;
                    }
                }
                let to_end = self.emit(Op::Jump(0), stmt.line as u32);
                let body_start = self.ops.len();
                self.patch(to_body, Op::JumpIfFalse(body_start));
                for s in body {
                    self.stmt(s)?;
                }
                let end = self.ops.len();
                self.patch(to_end, Op::Jump(end));
                Some(())
            }
            _ => None,
        }
    }
}

#[allow(clippy::needless_range_loop)]
fn fuse(ops: Vec<Ins>) -> Vec<Ins> {
    let old_len = ops.len();
    let mut map = vec![0usize; old_len + 1];
    let mut out: Vec<Ins> = Vec::with_capacity(old_len);
    let mut slots: Vec<Option<Ins>> = ops.into_iter().map(Some).collect();
    let mut i = 0usize;
    while i < old_len {
        let start = i;
        let line = slots[i].as_ref().unwrap().line;
        // [LoadParam, Const(Int), Compare, JumpIfFalse]
        if i + 3 < old_len {
            let fused = match (
                slots[i].as_ref(),
                slots[i + 1].as_ref(),
                slots[i + 2].as_ref(),
                slots[i + 3].as_ref(),
            ) {
                (Some(a), Some(b), Some(c), Some(d)) => match (&a.op, &b.op, &c.op, &d.op) {
                    (
                        Op::LoadParam(slot),
                        Op::Const(Value::Int(imm)),
                        Op::Compare(cmp),
                        Op::JumpIfFalse(target),
                    ) => Some(Op::JumpIfFalseSlotInt {
                        slot: *slot,
                        imm: *imm,
                        op: *cmp,
                        target: *target,
                    }),
                    _ => None,
                },
                _ => None,
            };
            if let Some(op) = fused {
                for j in start..start + 4 {
                    map[j] = out.len();
                }
                out.push(Ins { op, line });
                i += 4;
                map[i] = out.len();
                continue;
            }
        }
        // [LoadParam, Const(Int), Binary] / [LoadParam, Const(Int), Compare]
        if i + 2 < old_len {
            let fused = match (
                slots[i].as_ref(),
                slots[i + 1].as_ref(),
                slots[i + 2].as_ref(),
            ) {
                (Some(a), Some(b), Some(c)) => match (&a.op, &b.op, &c.op) {
                    (Op::LoadParam(slot), Op::Const(Value::Int(imm)), third) => match third {
                        Op::Binary(op) => Some(Op::BinarySlotInt {
                            slot: *slot,
                            imm: *imm,
                            op: *op,
                        }),
                        Op::Compare(op) => Some(Op::CompareSlotInt {
                            slot: *slot,
                            imm: *imm,
                            op: *op,
                        }),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            };
            if let Some(op) = fused {
                for j in start..start + 3 {
                    map[j] = out.len();
                }
                out.push(Ins { op, line });
                i += 3;
                map[i] = out.len();
                continue;
            }
        }
        // [LoadParam, Return]
        if i + 1 < old_len {
            let fused = match (slots[i].as_ref(), slots[i + 1].as_ref()) {
                (Some(a), Some(b)) => match (&a.op, &b.op) {
                    (Op::LoadParam(slot), Op::Return) => Some(Op::ReturnParam(*slot)),
                    _ => None,
                },
                _ => None,
            };
            if let Some(op) = fused {
                map[start] = out.len();
                out.push(Ins { op, line });
                i += 2;
                map[i] = out.len();
                continue;
            }
        }
        map[start] = out.len();
        out.push(slots[i].take().unwrap());
        i += 1;
        map[i] = out.len();
    }
    for ins in &mut out {
        match &mut ins.op {
            Op::Jump(t) | Op::JumpIfFalse(t) | Op::JumpIfFalseKeep(t) | Op::JumpIfTrueKeep(t) => {
                *t = map[*t];
            }
            Op::JumpIfFalseSlotInt { target, .. } => *target = map[*target],
            _ => {}
        }
    }
    out
}

pub fn compile_function(def: &FunctionDef) -> Option<FastCode> {
    if def.params.len() > 4 || def.params.iter().any(|p| p.variadic) {
        return None;
    }
    let mut c = Compiler {
        ops: Vec::with_capacity(def.body.len() * 6 + 2),
        params: def.params.len(),
        param_syms: def.params.iter().map(|p| p.name).collect(),
    };
    for stmt in &def.body {
        c.stmt(stmt)?;
    }
    let end_line = c.ops.last().map(|i| i.line).unwrap_or(0);
    c.emit(Op::Const(Value::Null), end_line);
    c.emit(Op::Return, end_line);
    let param_types: Vec<Option<TypeAnn>> = def.params.iter().map(|p| p.ty.clone()).collect();
    let simple_params = def
        .params
        .iter()
        .all(|p| p.ty.is_none() && p.default.is_none());
    Some(FastCode {
        ops: fuse(c.ops),
        param_types,
        simple_params,
    })
}
