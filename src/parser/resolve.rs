use crate::ast::*;
use crate::sym::Sym;
use std::rc::Rc;

fn resolve_expr(expr: &mut Expr, params: &[(Sym, u16)]) {
    match &mut expr.kind {
        ExprKind::Literal(_) => {}
        ExprKind::Str(parts) => {
            for part in parts {
                if let StrPart::Expr { expr, .. } = part {
                    resolve_expr(expr, params);
                }
            }
        }
        ExprKind::Ident { name, slot } => {
            *slot = params
                .iter()
                .find(|(sym, _)| sym == name)
                .map(|(_, i)| *i)
                .unwrap_or(NO_PARAM_SLOT);
        }
        ExprKind::Array(items) => {
            for e in items {
                resolve_expr(e, params);
            }
        }
        ExprKind::ListComp { iter, body, .. } => {
            resolve_expr(iter, params);
            resolve_expr(body, params);
        }
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            resolve_expr(cond, params);
            resolve_expr(then_expr, params);
            if let Some(e) = else_expr {
                resolve_expr(e, params);
            }
        }
        ExprKind::Dict(pairs) => {
            for (k, v) in pairs {
                resolve_expr(k, params);
                resolve_expr(v, params);
            }
        }
        ExprKind::Unary(_, e) => resolve_expr(e, params),
        ExprKind::Binary(_, l, r) | ExprKind::Logical(_, l, r) | ExprKind::Compare(_, l, r) => {
            resolve_expr(l, params);
            resolve_expr(r, params);
        }
        ExprKind::Call {
            callee,
            args,
            kwargs,
            ..
        } => {
            resolve_expr(callee, params);
            for a in args {
                resolve_expr(a, params);
            }
            for (_, e) in kwargs {
                resolve_expr(e, params);
            }
        }
        ExprKind::Placeholder => {}
        ExprKind::Attr { object, .. } => resolve_expr(object, params),
        ExprKind::Index { object, index } => {
            resolve_expr(object, params);
            resolve_expr(index, params);
        }
        ExprKind::Slice {
            object,
            start,
            stop,
            step,
        } => {
            resolve_expr(object, params);
            if let Some(e) = start {
                resolve_expr(e, params);
            }
            if let Some(e) = stop {
                resolve_expr(e, params);
            }
            if let Some(e) = step {
                resolve_expr(e, params);
            }
        }
        ExprKind::Lambda(def) => resolve_function(Rc::make_mut(def), params),
        ExprKind::MatchTest { subject, .. } => resolve_expr(subject, params),
        ExprKind::Match { subject, arms, .. } => {
            resolve_expr(subject, params);
            for arm in arms {
                match &mut arm.body {
                    MatchArmBody::Expr(body) => resolve_expr(body, params),
                    MatchArmBody::Block(body) => resolve_stmts(body, params),
                }
            }
        }
    }
}

fn resolve_function(def: &mut FunctionDef, outer_params: &[(Sym, u16)]) {
    for param in &mut def.params {
        if let Some(default) = &mut param.default {
            resolve_expr(default, outer_params);
        }
    }
    let own: Vec<(Sym, u16)> = def
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name, i as u16))
        .collect();
    resolve_stmts(&mut def.body, &own);
}

fn resolve_stmts(stmts: &mut [Stmt], params: &[(Sym, u16)]) {
    for stmt in stmts {
        match &mut stmt.kind {
            StmtKind::Import { .. } => {}
            StmtKind::Assign { targets, rhs, .. } => {
                for t in targets {
                    match t {
                        Target::Index { object, index } => {
                            resolve_expr(object, params);
                            resolve_expr(index, params);
                        }
                        Target::Attr { object, .. } => resolve_expr(object, params),
                        Target::Name { .. } => {}
                    }
                }
                match rhs {
                    Rhs::Single(e) => resolve_expr(e, params),
                    Rhs::List(es) => {
                        for e in es {
                            resolve_expr(e, params);
                        }
                    }
                }
            }
            StmtKind::Expr(e) => resolve_expr(e, params),
            StmtKind::If {
                branches,
                else_body,
            } => {
                for (cond, body) in branches {
                    resolve_expr(cond, params);
                    resolve_stmts(body, params);
                }
                if let Some(body) = else_body {
                    resolve_stmts(body, params);
                }
            }
            StmtKind::Unless {
                cond,
                body,
                else_body,
            } => {
                resolve_expr(cond, params);
                resolve_stmts(body, params);
                if let Some(body) = else_body {
                    resolve_stmts(body, params);
                }
            }
            StmtKind::For { iter, body, .. } => {
                resolve_expr(iter, params);
                resolve_stmts(body, params);
            }
            StmtKind::While { cond, body } => {
                resolve_expr(cond, params);
                resolve_stmts(body, params);
            }
            StmtKind::FnDecl(def) => {
                resolve_function(Rc::make_mut(def), params);
            }
            StmtKind::ClassDecl { parent, body, .. } => {
                if let Some(p) = parent {
                    resolve_expr(p, params);
                }
                for item in body {
                    match &mut item.kind {
                        StmtKind::FnDecl(def) => resolve_function(Rc::make_mut(def), params),
                        StmtKind::Assign { targets, rhs, .. } => {
                            for t in targets {
                                match t {
                                    Target::Index { object, index } => {
                                        resolve_expr(object, params);
                                        resolve_expr(index, params);
                                    }
                                    Target::Attr { object, .. } => resolve_expr(object, params),
                                    Target::Name { .. } => {}
                                }
                            }
                            match rhs {
                                Rhs::Single(e) => resolve_expr(e, params),
                                Rhs::List(es) => {
                                    for e in es {
                                        resolve_expr(e, params);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            StmtKind::Try {
                body,
                catch,
                finally_body,
            } => {
                resolve_stmts(body, params);
                if let Some((_, body)) = catch {
                    resolve_stmts(body, params);
                }
                if let Some(body) = finally_body {
                    resolve_stmts(body, params);
                }
            }
            StmtKind::Return(Some(e), _) => resolve_expr(e, params),
            StmtKind::Return(None, _) | StmtKind::Break(_) | StmtKind::Continue(_) => {}
        }
    }
}

pub(super) fn resolve_program(stmts: &mut [Stmt]) {
    resolve_stmts(stmts, &[]);
}
