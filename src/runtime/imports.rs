use super::{ExecResult, Runtime, Signal};
use crate::builtin;
use crate::parser::{parse_program_all, ParseError};
use crate::value::{Module, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn format_import_syntax_error(display_name: &str, errs: &[ParseError]) -> String {
    let first = &errs[0];
    let mut msg = format!(
        "failed to import '{}': {}:{}: syntax error: {}",
        display_name, first.line, first.col, first.msg
    );
    if errs.len() > 1 {
        msg.push_str(&format!(
            " (and {} more syntax error(s) in the module)",
            errs.len() - 1
        ));
    }
    msg
}

impl Runtime {
    pub(super) fn load_file_module(
        &mut self,
        file: &Path,
        display_name: &str,
        line: usize,
    ) -> ExecResult<Value> {
        let key = format!("file:{}", file.display());
        if let Some(m) = self.module_cache.get(&key) {
            return Ok(Value::Module(m.clone()));
        }
        let src = fs::read_to_string(file).map_err(|e| {
            self.fail_at(
                line,
                format!("cannot read module '{}': {}", display_name, e),
            )
        })?;
        let stmts = parse_program_all(&src, 1)
            .map_err(|errs| self.fail_at(line, format_import_syntax_error(display_name, &errs)))?;
        let module = Module::new(display_name);
        self.module_cache.insert(key.clone(), module.clone());

        let module_env = self.builtins.child();
        let dir = file
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        self.dir_stack.push(dir);
        self.push_source(display_name, &src);
        let result = self.exec_stmts(&stmts, &module_env);
        self.pop_source();
        self.dir_stack.pop();

        match result {
            Ok(()) => {
                module.attach_env(module_env);
                Ok(Value::Module(module))
            }
            Err(Signal::Error(err)) => {
                self.module_cache.remove(&key);
                match err {
                    Value::Str(msg) => {
                        Err(self
                            .fail_at(line, format!("while importing '{}': {}", display_name, msg)))
                    }
                    other => Err(Signal::Error(other)),
                }
            }
            Err(Signal::Return(_)) => {
                self.module_cache.remove(&key);
                Err(self.fail_at(
                    line,
                    format!("'return' outside function in module '{}'", display_name),
                ))
            }
            Err(Signal::Break) | Err(Signal::Continue) => {
                self.module_cache.remove(&key);
                Err(self.fail_at(
                    line,
                    format!("loop control outside loop in module '{}'", display_name),
                ))
            }
        }
    }

    pub fn import(&mut self, path: &[String], line: usize) -> ExecResult<Value> {
        if path.is_empty() {
            return Err(self.fail_at(line, "empty import path"));
        }

        if path[0] != "local" {
            if path.len() == 1 {
                let name = &path[0];
                if let Some(module) = self.load_builtin_module(name, line)? {
                    return Ok(module);
                }
            }
            let wanted = path.join(".");
            return Err(self.fail_at(
                line,
                format!(
                    "unknown module '{}' (use import:local.{} for a local file)",
                    wanted, wanted
                ),
            ));
        }

        let parts: Vec<String> = path[1..].to_vec();
        if parts.is_empty() {
            return Err(self.fail_at(
                line,
                "'import:local' needs a module name, for example import:local.utils",
            ));
        }

        let display = parts.join(".");
        let mut bases = Vec::new();
        if let Some(dir) = self.dir_stack.last() {
            bases.push(dir.clone());
        }
        if let Ok(cwd) = env::current_dir() {
            if !bases.contains(&cwd) {
                bases.push(cwd);
            }
        }

        let mut found: Option<PathBuf> = None;
        'search: for base in &bases {
            let mut p = base.clone();
            for seg in &parts {
                p.push(seg);
            }
            let mut as_file = p.clone();
            as_file.set_extension("ayi");
            let candidates = [as_file, p.join("main.ayi"), p.join("__init__.ayi")];
            for cand in candidates {
                if cand.is_file() {
                    let canon = fs::canonicalize(&cand).unwrap_or(cand);
                    found = Some(canon);
                    break 'search;
                }
            }
        }
        let Some(file) = found else {
            let hint = if parts.len() > 1 {
                format!(
                    " (looked for {}.ayi next to the importing file)",
                    parts.join("/")
                )
            } else {
                String::new()
            };
            return Err(self.fail_at(line, format!("cannot find module '{}'{}", display, hint)));
        };
        self.load_file_module(&file, &display, line)
    }

    pub(super) fn load_builtin_module(
        &mut self,
        name: &str,
        _line: usize,
    ) -> ExecResult<Option<Value>> {
        let key = format!("builtin:{}", name);
        if let Some(m) = self.module_cache.get(&key) {
            return Ok(Some(Value::Module(m.clone())));
        }
        match builtin::make_module(self, name) {
            Some(module) => {
                self.module_cache.insert(key, module.clone());
                Ok(Some(Value::Module(module)))
            }
            None => Ok(None),
        }
    }
}
