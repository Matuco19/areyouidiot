use crate::ast::{BinOp, MatchArmBody, Stmt, StmtKind};
use crate::builtin;
use crate::value::{Env, Module, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::rc::Rc;

mod call;
mod class;
mod comp;
mod expr;
mod fast;
mod imports;
mod object;
mod ops;
mod stmt;

pub enum Signal {
    Error(Value),
    Return(Value),
    Break,
    Continue,
}

pub type ExecResult<T> = Result<T, Signal>;

pub struct SourceInfo {
    pub name: String,
    pub lines: Vec<String>,
}

#[derive(Clone)]
pub struct ErrorLocation {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub source_line: String,
}

pub fn source_lines(src: &str) -> Vec<String> {
    src.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect()
}

pub struct Runtime {
    pub builtins: Env,
    pub globals: Env,
    pub module_cache: HashMap<String, Rc<Module>>,
    pub dir_stack: Vec<PathBuf>,
    pub script_args: Vec<String>,
    pub call_depth: usize,
    pub max_call_depth: usize,
    pub loop_depth: usize,
    pub fn_depth: usize,
    pub regex_cache: HashMap<String, Rc<crate::regex::Regex>>,
    call_lines: Vec<usize>,
    scope_pool: Vec<Env>,
    vm_stack: Vec<Value>,
    source_stack: Vec<Rc<SourceInfo>>,
    last_error: RefCell<Option<ErrorLocation>>,
}

impl Runtime {
    pub fn set_source(&mut self, name: &str, src: &str) {
        self.source_stack.clear();
        self.source_stack.push(Rc::new(SourceInfo {
            name: name.to_string(),
            lines: source_lines(src),
        }));
        self.last_error.replace(None);
    }

    pub fn push_source(&mut self, name: &str, src: &str) {
        self.source_stack.push(Rc::new(SourceInfo {
            name: name.to_string(),
            lines: source_lines(src),
        }));
    }

    pub fn pop_source(&mut self) {
        self.source_stack.pop();
    }

    pub fn last_error(&self) -> Option<ErrorLocation> {
        self.last_error.borrow().clone()
    }

    pub fn current_line(&self) -> usize {
        self.call_lines.last().copied().unwrap_or(0)
    }

    pub fn location_at(&self, line: usize) -> (String, usize, usize) {
        match self.source_stack.last() {
            Some(src) => {
                let text = if line > 0 {
                    src.lines.get(line - 1).map(String::as_str).unwrap_or("")
                } else {
                    ""
                };
                let col = text.chars().take_while(|c| c.is_whitespace()).count() + 1;
                (src.name.clone(), line, col)
            }
            None => (String::from("<unknown>"), line, 1),
        }
    }

    pub fn fail_at(&self, line: usize, msg: impl AsRef<str>) -> Signal {
        if let Some(src) = self.source_stack.last() {
            let text = if line > 0 {
                src.lines.get(line - 1).cloned().unwrap_or_default()
            } else {
                String::new()
            };
            let col = text.chars().take_while(|c| c.is_whitespace()).count() + 1;
            *self.last_error.borrow_mut() = Some(ErrorLocation {
                file: src.name.clone(),
                line,
                col,
                source_line: text,
            });
        } else {
            *self.last_error.borrow_mut() = None;
        }
        let prefix = if line > 0 {
            format!("line {}: ", line)
        } else {
            String::new()
        };
        Signal::Error(Value::str(format!("{}{}", prefix, msg.as_ref())))
    }

    pub fn fail(&self, msg: impl AsRef<str>) -> Signal {
        self.fail_at(self.current_line(), msg)
    }

    pub fn new(script_args: Vec<String>, script_path: Option<&Path>) -> Runtime {
        let builtins = Env::new_root();
        builtin::install(&builtins);
        let globals = builtins.child();
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let base_dir = match script_path {
            Some(p) => {
                let abs = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    cwd.join(p)
                };
                abs.parent()
                    .map(|x| x.to_path_buf())
                    .unwrap_or_else(|| cwd.clone())
            }
            None => cwd,
        };
        Runtime {
            builtins,
            globals,
            module_cache: HashMap::new(),
            dir_stack: vec![base_dir],
            script_args,
            call_depth: 0,
            max_call_depth: 256,
            loop_depth: 0,
            fn_depth: 0,
            call_lines: Vec::new(),
            scope_pool: Vec::new(),
            vm_stack: Vec::with_capacity(256),
            source_stack: Vec::new(),
            last_error: RefCell::new(None),
            regex_cache: HashMap::new(),
        }
    }

    pub fn exec_stmts(&mut self, stmts: &[Stmt], env: &Env) -> ExecResult<()> {
        for stmt in stmts {
            self.exec_stmt(stmt, env)?;
        }
        Ok(())
    }

    pub fn add_values(&mut self, a: Value, b: Value) -> ExecResult<Value> {
        let line = self.current_line();
        self.apply_binop(BinOp::Add, a, b, line)
    }

    pub fn exec_program(&mut self, stmts: &[Stmt]) -> ExecResult<()> {
        let env = self.globals.clone();
        self.exec_stmts(stmts, &env)
    }

    pub fn call_from_builtin(&mut self, callee: Value, args: Vec<Value>) -> ExecResult<Value> {
        let line = self.current_line();
        self.call_value(callee, args, line)
    }

    pub fn exec_repl(&mut self, stmts: &[Stmt]) -> ExecResult<()> {
        let env = self.globals.clone();
        for stmt in stmts {
            if let StmtKind::Expr(e) = &stmt.kind {
                let v = self.eval_expr(e, &env)?;
                if !matches!(v, Value::Null) {
                    println!("{}", v.repr());
                }
            } else {
                self.exec_stmt(stmt, &env)?;
            }
        }
        Ok(())
    }

    pub(super) fn eval_match_body(&mut self, body: &MatchArmBody, env: &Env) -> ExecResult<Value> {
        match body {
            MatchArmBody::Expr(e) => self.eval_expr(e, env),
            MatchArmBody::Block(stmts) => self.eval_block_value(stmts, env),
        }
    }

    fn eval_block_value(&mut self, stmts: &[Stmt], env: &Env) -> ExecResult<Value> {
        let Some((last, rest)) = stmts.split_last() else {
            return Ok(Value::Null);
        };
        self.exec_stmts(rest, env)?;
        match &last.kind {
            StmtKind::Expr(e) => self.eval_expr(e, env),
            _ => {
                self.exec_stmt(last, env)?;
                Ok(Value::Null)
            }
        }
    }
}
