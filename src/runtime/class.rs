use super::{ExecResult, Runtime};
use crate::ast::{AssignOp, Expr, Rhs, Stmt, StmtKind, Target};
use crate::fast_hash::FxHashMap;
use crate::fastvm;
use crate::sym::Sym;
use crate::value::*;
use std::cell::RefCell;
use std::rc::Rc;

impl Runtime {
    pub(super) fn exec_class(
        &mut self,
        name: &str,
        parent_expr: Option<&Expr>,
        body: &[Stmt],
        env: &Env,
        line: usize,
    ) -> ExecResult<()> {
        let parent = match parent_expr {
            Some(e) => match self.eval_expr(e, env)? {
                Value::Class(c) => Some(c),
                other => {
                    return Err(self.fail_at(
                        line,
                        format!(
                            "parent of class '{}' must be a class, got '{}'",
                            name,
                            other.type_name()
                        ),
                    ))
                }
            },
            None => None,
        };
        let class_env = env.child();
        let mut methods: FxHashMap<String, Rc<Function>> = FxHashMap::default();
        let mut defaults: FxHashMap<String, Value> = FxHashMap::default();
        for item in body {
            let item_line = item.line;
            match &item.kind {
                StmtKind::FnDecl(def) => {
                    let f = Rc::new(Function {
                        def: def.clone(),
                        closure: class_env.clone(),
                        fast: fastvm::compile_function(def).map(Rc::new),
                    });
                    class_env.define_raw(
                        Sym::new(&def.name),
                        Binding { value: Value::Function(f.clone()), ty: None },
                    );
                    methods.insert(def.name.clone(), f);
                }
                StmtKind::Assign { targets, op: AssignOp::Set, rhs } => {
                    let values = self.eval_rhs_values(rhs, &class_env)?;
                    let names: Vec<String> = targets
                        .iter()
                        .map(|t| match t {
                            Target::Name { name, ty: None } => Ok(name.as_str().to_string()),
                            Target::Name { name, ty: Some(_) } => Err(self.fail_at(
                                item_line,
                                format!("class field '{}' cannot have a type annotation", name.as_str()),
                            )),
                            _ => Err(self.fail_at(item_line, "class fields must be plain names")),
                        })
                        .collect::<ExecResult<Vec<_>>>()?;
                    let items: Vec<Value> = if names.len() == 1 {
                        vec![match rhs {
                            Rhs::Single(_) => values.into_iter().next().unwrap_or(Value::Null),
                            Rhs::List(_) => Value::array(values),
                        }]
                    } else {
                        match rhs {
                            Rhs::List(_) => {
                                if values.len() != names.len() {
                                    return Err(self.fail_at(item_line, "class field unpacking count mismatch"));
                                }
                                values
                            }
                            Rhs::Single(_) => {
                                let v = values.into_iter().next().unwrap_or(Value::Null);
                                self.unpack_value(v, names.len(), item_line)?
                            }
                        }
                    };
                    for (n, v) in names.into_iter().zip(items) {
                        class_env.define_raw(Sym::new(&n), Binding { value: v.clone(), ty: None });
                        defaults.insert(n, v);
                    }
                }
                _ => {
                    return Err(self.fail_at(
                        item_line,
                        "class body may only contain field assignments ('name = value') and 'fn' methods",
                    ))
                }
            }
        }
        let class = Class::new(name, parent, methods, defaults);
        let class_value = Value::Class(class);
        let class_sym = Sym::new(name);
        class_env.define_raw(
            class_sym,
            Binding {
                value: class_value.clone(),
                ty: None,
            },
        );
        env.assign(class_sym, class_value, None)
            .map_err(|e| self.fail_at(line, e))?;
        Ok(())
    }

    fn new_instance(class: &Rc<Class>) -> Rc<RefCell<Instance>> {
        Rc::new(RefCell::new(Instance {
            class: class.clone(),
            fields: class.defaults.clone(),
        }))
    }

    pub(super) fn instantiate(
        &mut self,
        class: &Rc<Class>,
        args: Vec<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        let inst = Self::new_instance(class);
        if let Some(init) = class.constructor.clone() {
            self.call_function(&init, Some(inst.clone()), args, line)?;
        } else if !args.is_empty() {
            return Err(self.fail_at(
                line,
                format!(
                    "class '{}' takes no arguments ({} given)",
                    class.name,
                    args.len()
                ),
            ));
        }
        Ok(Value::Instance(inst))
    }

    pub(super) fn instantiate_kw(
        &mut self,
        class: &Rc<Class>,
        pos: &[Value],
        kw: &[(Sym, Value)],
        line: usize,
    ) -> ExecResult<Value> {
        let inst = Self::new_instance(class);
        if let Some(init) = class.constructor.clone() {
            self.call_function_kw(&init, Some(inst.clone()), pos, kw, line)?;
        } else if !pos.is_empty() || !kw.is_empty() {
            return Err(self.fail_at(
                line,
                format!(
                    "class '{}' takes no arguments ({} given)",
                    class.name,
                    pos.len() + kw.len()
                ),
            ));
        }
        Ok(Value::Instance(inst))
    }
}
