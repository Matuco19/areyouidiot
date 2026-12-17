use crate::ast::*;
use crate::sym::Sym;
use std::rc::Rc;

fn resolve_expr(expr: &mut Expr, params: &[(Sym, u16)]) {
    match &mut expr.kind {
        ExprKind::Literal(_) => {}
        ExprKind::Str(parts) => {
            for part in parts {
                if let StrPart::Expr(e) = part {
                    resolve_expr(e, params);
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
        ExprKind::Call { callee, args } => {
            resolve_expr(callee, params);
            for a in args {
                resolve_expr(a, params);
            }
        }
        ExprKind::Attr { object, .. } => resolve_expr(object, params),
        ExprKind::Index { object, index } => {
            resolve_expr(object, params);
            resolve_expr(index, params);
        }
        ExprKind::Slice { object, start, stop, step } => {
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
    todo!("stmt")
}