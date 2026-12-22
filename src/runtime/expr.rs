use super::{ExecResult, Runtime};
use crate::ast::*;
use crate::fastvm;
use crate::value::*;
use std::cmp::Ordering;
use std::rc::Rc;

impl Runtime {
    pub fn eval_expr(&mut self, expr: &Expr, env: &Env) -> ExecResult<Value> {
        let line = expr.line;
        match &expr.kind {
            ExprKind::Literal(lit) => Ok(match lit {
                Literal::Null => Value::Null,
                Literal::Bool(b) => Value::Bool(*b),
                Literal::Int(i) => Value::Int(*i),
                Literal::Float(f) => Value::Float(*f),
                Literal::Big(b) => Value::Big(b.clone()),
            }),
            ExprKind::Str(parts) => {
                let mut out = String::new();
                for part in parts {
                    match part {
                        StrPart::Lit(s) => out.push_str(s),
                        StrPart::Expr(e) => {
                            let v = self.eval_expr(e, env)?;
                            out.push_str(&v.display());
                        }
                    }
                }
                Ok(Value::str(out))
            }
            ExprKind::Ident { name, slot } => {
                if *slot != NO_PARAM_SLOT {
                    if let Some(v) = env.get_param_slot(*slot as usize, *name) {
                        return Ok(v);
                    }
                }
                env.get(*name)
                    .ok_or_else(|| self.fail_at(line, format!("undefined variable '{}'", name.as_str())))
            }
            ExprKind::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for e in items {
                    out.push(self.eval_expr(e, env)?);
                }
                Ok(Value::array(out))
            }
            ExprKind::Dict(pairs) => {
                let mut d = Dict::new();
                for (k, v) in pairs {
                    let kv = self.eval_expr(k, env)?;
                    let key = key_from_value(&kv).map_err(|e| self.fail_at(line, e))?;
                    let vv = self.eval_expr(v, env)?;
                    d.insert(key, vv);
                }
                Ok(Value::dict(d))
            }
            ExprKind::Unary(op, operand) => {
                let v = self.eval_expr(operand, env)?;
                self.apply_unop(*op, v, line)
            }
            ExprKind::Binary(op, l, r) => {
                let lv = self.eval_expr(l, env)?;
                let rv = self.eval_expr(r, env)?;
                if let (Value::Int(a), Value::Int(b)) = (&lv, &rv) {
                    match op {
                        BinOp::Add => {
                            if let Some(v) = a.checked_add(*b) {
                                return Ok(Value::Int(v));
                            }
                        }
                        BinOp::Sub => {
                            if let Some(v) = a.checked_sub(*b) {
                                return Ok(Value::Int(v));
                            }
                        }
                        BinOp::Mul => {
                            if let Some(v) = a.checked_mul(*b) {
                                return Ok(Value::Int(v));
                            }
                        }
                        _ => {}
                    }
                }
                self.apply_binop(*op, lv, rv, line)
            }
            ExprKind::Logical(op, l, r) => {
                let lv = self.eval_expr(l, env)?;
                match op {
                    LogOp::And => {
                        if lv.truthy() {
                            self.eval_expr(r, env)
                        } else {
                            Ok(lv)
                        }
                    }
                    LogOp::Or => {
                        if lv.truthy() {
                            Ok(lv)
                        } else {
                            self.eval_expr(r, env)
                        }
                    }
                }
            }
            ExprKind::Compare(op, l, r) => {
                let lv = self.eval_expr(l, env)?;
                let rv = self.eval_expr(r, env)?;
                if let (Value::Int(a), Value::Int(b)) = (&lv, &rv) {
                    match op {
                        CmpOp::Eq => return Ok(Value::Bool(a == b)),
                        CmpOp::Ne => return Ok(Value::Bool(a != b)),
                        CmpOp::Lt => return Ok(Value::Bool(a < b)),
                        CmpOp::Le => return Ok(Value::Bool(a <= b)),
                        CmpOp::Gt => return Ok(Value::Bool(a > b)),
                        CmpOp::Ge => return Ok(Value::Bool(a >= b)),
                        _ => {}
                    }
                }
                let result = match op {
                    CmpOp::Eq => values_equal(&lv, &rv),
                    CmpOp::Ne => !values_equal(&lv, &rv),
                    CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => {
                        let ord = compare_values(&lv, &rv).map_err(|e| self.fail_at(line, e))?;
                        match op {
                            CmpOp::Lt => ord == Ordering::Less,
                            CmpOp::Le => ord != Ordering::Greater,
                            CmpOp::Gt => ord == Ordering::Greater,
                            CmpOp::Ge => ord != Ordering::Less,
                            _ => unreachable!(),
                        }
                    }
                    CmpOp::In => contains_value(&rv, &lv).map_err(|e| self.fail_at(line, e))?,
                    CmpOp::NotIn => !contains_value(&rv, &lv).map_err(|e| self.fail_at(line, e))?,
                };
                Ok(Value::Bool(result))
            }
            ExprKind::Call { callee, args } => {
                let f = self.eval_expr(callee, env)?;
                match args.len() {
                    0 => self.dispatch_call(f, &[], line),
                    1 => {
                        let a0 = self.eval_expr(&args[0], env)?;
                        self.dispatch_call(f, &[a0], line)
                    }
                    2 => {
                        let a0 = self.eval_expr(&args[0], env)?;
                        let a1 = self.eval_expr(&args[1], env)?;
                        self.dispatch_call(f, &[a0, a1], line)
                    }
                    3 => {
                        let a0 = self.eval_expr(&args[0], env)?;
                        let a1 = self.eval_expr(&args[1], env)?;
                        let a2 = self.eval_expr(&args[2], env)?;
                        self.dispatch_call(f, &[a0, a1, a2], line)
                    }
                    4 => {
                        let a0 = self.eval_expr(&args[0], env)?;
                        let a1 = self.eval_expr(&args[1], env)?;
                        let a2 = self.eval_expr(&args[2], env)?;
                        let a3 = self.eval_expr(&args[3], env)?;
                        self.dispatch_call(f, &[a0, a1, a2, a3], line)
                    }
                    _ => {
                        let mut vals = Vec::with_capacity(args.len());
                        for a in args {
                            vals.push(self.eval_expr(a, env)?);
                        }
                        self.call_value(f, vals, line)
                    }
                }
            }
            ExprKind::Attr { object, name } => {
                let obj = self.eval_expr(object, env)?;
                self.get_attr(&obj, name, line)
            }
            ExprKind::Index { object, index } => {
                let obj = self.eval_expr(object, env)?;
                let idx = self.eval_expr(index, env)?;
                self.index_get(&obj, &idx, line)
            }
            ExprKind::Slice { object, start, stop, step } => {
                let obj = self.eval_expr(object, env)?;
                let s = match start {
                    Some(e) => Some(self.eval_expr(e, env)?),
                    None => None,
                };
                let e = match stop {
                    Some(e) => Some(self.eval_expr(e, env)?),
                    None => None,
                };
                let st = match step {
                    Some(e) => Some(self.eval_expr(e, env)?),
                    None => None,
                };
                self.slice_value(&obj, s, e, st, line)
            }
            ExprKind::Lambda(def) => Ok(Value::Function(Rc::new(Function {
                def: def.clone(),
                closure: env.clone(),
                fast: fastvm::compile_function(def).map(Rc::new),
            }))),
            ExprKind::MatchTest { subject, pattern } => {
                let v = self.eval_expr(subject, env)?;
                Ok(Value::Bool(pattern_matches(&v, pattern)))
            }
            ExprKind::Match { subject, arms, int_dispatch } => {
                let v = self.eval_expr(subject, env)?;
                if let Some(map) = int_dispatch {
                    if let Value::Int(i) = &v {
                        if let Some(&idx) = map.get(i) {
                            return self.eval_expr(&arms[idx].1, env);
                        }
                    }
                    return Ok(Value::Null);
                }
                for (pattern, body) in arms {
                    if pattern_matches(&v, pattern) {
                        return self.eval_expr(body, env);
                    }
                }
                Ok(Value::Null)
            }
        }
    }
}
