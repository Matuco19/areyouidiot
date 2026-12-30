use super::{ExecResult, Runtime};
use crate::builtin;
use crate::sym::Sym;
use crate::value::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

impl Runtime {
    pub(super) fn instantiate(
        &mut self,
        class: &Rc<Class>,
        args: Vec<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        let mut fields = HashMap::new();
        collect_defaults(class, &mut fields);
        let inst = Rc::new(RefCell::new(Instance {
            class: class.clone(),
            fields,
        }));
        if let Some(init) = class.find_method("init") {
            self.call_function(init, Some(inst.clone()), args, line)?;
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
        let mut fields = HashMap::new();
        collect_defaults(class, &mut fields);
        let inst = Rc::new(RefCell::new(Instance {
            class: class.clone(),
            fields,
        }));
        if let Some(init) = class.find_method("init") {
            self.call_function_kw(init, Some(inst.clone()), pos, kw, line)?;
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

    pub(super) fn index_to_i64(&self, idx: &Value, line: usize) -> ExecResult<i64> {
        match idx {
            Value::Int(i) => Ok(*i),
            Value::Big(b) => b
                .to_i64()
                .ok_or_else(|| self.fail_at(line, "index is too large")),
            other => Err(self.fail_at(
                line,
                format!("indices must be integers, got '{}'", other.type_name()),
            )),
        }
    }

    pub(super) fn normalize_index(
        &self,
        idx: i64,
        len: usize,
        what: &str,
        line: usize,
    ) -> ExecResult<usize> {
        let n = len as i64;
        let actual = if idx < 0 { idx + n } else { idx };
        if actual < 0 || actual >= n {
            Err(self.fail_at(
                line,
                format!("{} index {} out of range (length {})", what, idx, len),
            ))
        } else {
            Ok(actual as usize)
        }
    }

    pub fn index_get(&mut self, obj: &Value, idx: &Value, line: usize) -> ExecResult<Value> {
        match obj {
            Value::Array(a) => {
                let i = self.index_to_i64(idx, line)?;
                let arr = a.borrow();
                let pos = self.normalize_index(i, arr.len(), "array", line)?;
                Ok(arr[pos].clone())
            }
            Value::Str(s) => {
                let i = self.index_to_i64(idx, line)?;
                let chars: Vec<char> = s.chars().collect();
                let pos = self.normalize_index(i, chars.len(), "string", line)?;
                Ok(Value::str(chars[pos].to_string()))
            }
            Value::Dict(d) => {
                let key = key_from_value(idx).map_err(|e| self.fail_at(line, e))?;
                d.borrow().get(&key).cloned().ok_or_else(|| {
                    self.fail_at(line, format!("key {} not found in dictionary", idx.repr()))
                })
            }
            other => Err(self.fail_at(
                line,
                format!("'{}' object is not subscriptable", other.type_name()),
            )),
        }
    }

    pub fn index_set(
        &mut self,
        obj: &Value,
        idx: Value,
        value: Value,
        line: usize,
    ) -> ExecResult<()> {
        match obj {
            Value::Array(a) => {
                let i = self.index_to_i64(&idx, line)?;
                let mut arr = a.borrow_mut();
                let pos = self.normalize_index(i, arr.len(), "array", line)?;
                arr[pos] = value;
                Ok(())
            }
            Value::Dict(d) => {
                let key = key_from_value(&idx).map_err(|e| self.fail_at(line, e))?;
                d.borrow_mut().insert(key, value);
                Ok(())
            }
            Value::Str(_) => Err(self.fail_at(
                line,
                "strings are immutable; index assignment is not allowed",
            )),
            other => Err(self.fail_at(
                line,
                format!(
                    "'{}' object does not support index assignment",
                    other.type_name()
                ),
            )),
        }
    }

    pub fn set_attr(
        &mut self,
        obj: &Value,
        name: &str,
        value: Value,
        line: usize,
    ) -> ExecResult<()> {
        match obj {
            Value::Instance(inst) => {
                inst.borrow_mut().fields.insert(name.to_string(), value);
                Ok(())
            }
            Value::Dict(d) => {
                d.borrow_mut().insert(Key::Str(Rc::from(name)), value);
                Ok(())
            }
            Value::Module(_) => Err(self.fail_at(line, "module attributes are read-only")),
            other => Err(self.fail_at(
                line,
                format!(
                    "cannot set attribute '{}' on '{}' object",
                    name,
                    other.type_name()
                ),
            )),
        }
    }

    pub fn get_attr(&mut self, obj: &Value, name: &str, line: usize) -> ExecResult<Value> {
        match obj {
            Value::Instance(inst) => {
                let class = {
                    let i = inst.borrow();
                    if let Some(v) = i.fields.get(name) {
                        return Ok(v.clone());
                    }
                    i.class.clone()
                };
                if let Some(f) = class.find_method(name) {
                    return Ok(Value::BoundMethod {
                        function: f.clone(),
                        instance: inst.clone(),
                    });
                }
                Err(self.fail_at(
                    line,
                    format!("'{}' object has no attribute '{}'", class.name, name),
                ))
            }
            Value::Class(c) => {
                if let Some(f) = c.find_method(name) {
                    return Ok(Value::Function(f.clone()));
                }
                if let Some(v) = c.find_default(name) {
                    return Ok(v.clone());
                }
                Err(self.fail_at(
                    line,
                    format!("class '{}' has no attribute '{}'", c.name, name),
                ))
            }
            Value::Module(m) => m.get(name).ok_or_else(|| {
                self.fail_at(
                    line,
                    format!("module '{}' has no attribute '{}'", m.name, name),
                )
            }),
            Value::Dict(d) => {
                if builtin::has_method(obj, name) {
                    return Ok(Value::BoundNative {
                        receiver: Box::new(obj.clone()),
                        name: Rc::from(name),
                    });
                }
                if let Some(v) = d.borrow().get_str(name) {
                    return Ok(v);
                }
                Err(self.fail_at(line, format!("dict has no key or method '{}'", name)))
            }
            Value::Array(_) | Value::Str(_) => {
                if builtin::has_method(obj, name) {
                    return Ok(Value::BoundNative {
                        receiver: Box::new(obj.clone()),
                        name: Rc::from(name),
                    });
                }
                Err(self.fail_at(
                    line,
                    format!("'{}' object has no method '{}'", obj.type_name(), name),
                ))
            }
            other => Err(self.fail_at(
                line,
                format!("'{}' object has no attribute '{}'", other.type_name(), name),
            )),
        }
    }

    pub fn iter_values(&self, value: &Value, line: usize) -> ExecResult<Vec<Value>> {
        match value {
            Value::Array(a) => Ok(a.borrow().clone()),
            Value::Str(s) => Ok(s.chars().map(|c| Value::str(c.to_string())).collect()),
            Value::Dict(d) => Ok(d.borrow().keys()),
            Value::Module(m) => Ok(m.names().into_iter().map(Value::str).collect()),
            other => Err(self.fail_at(
                line,
                format!("'{}' object is not iterable", other.type_name()),
            )),
        }
    }

    pub(super) fn call_method_value(
        &mut self,
        receiver: &Value,
        name: &str,
        args: Vec<Value>,
        line: usize,
    ) -> ExecResult<Value> {
        self.call_lines.push(line);
        let result = match builtin::call_method(self, receiver, name, args) {
            Some(r) => r,
            None => Err(self.fail_at(
                line,
                format!("'{}' object has no method '{}'", receiver.type_name(), name),
            )),
        };
        self.call_lines.pop();
        result
    }
}

fn collect_defaults(c: &Class, out: &mut HashMap<String, Value>) {
    if let Some(p) = &c.parent {
        collect_defaults(p, out);
    }
    for (k, v) in &c.defaults {
        out.insert(k.clone(), v.clone());
    }
}
