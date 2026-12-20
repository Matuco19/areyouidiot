use super::{ExecResult, Runtime};
use crate::fastvm::FastCode;
use crate::value::*;
use std::rc::Rc;

impl Runtime {
    pub(super) fn run_fast(&mut self, f: &Rc<Function>, fast: &FastCode, locals: &mut [Value], base: usize) -> ExecResult<Value> {
        todo!("run fast vroooom")
    }

    pub(super) fn exec_fast(&mut self, f: &Rc<Function>, fast: &FastCode, locals: &mut [Value]) -> ExecResult<Value> {
        let base = self.vm_stack.len();
        let result = self.run_fast(f, fast, locals, base);
        if result.is_err() {
            self.vm_stack.truncate(base);
        }
        result
    }

    #[inline]
    pub(super) fn call_fast_with_locals(&mut self, f: &Rc<Function>, fast: &FastCode, locals: &mut [Value], line: usize) -> ExecResult<Value> {
        if self.call_depth >= self.max_call_depth {
            return Err(self.fail_at(line, format!("maximum recursion depth ({}) exceeded", self.max_call_depth)));
        }
        self.call_depth += 1;
        let body = self.exec_fast(f, fast, locals);
        self.call_depth -= 1;
        match body {
            Ok(value) => self.check_return_value(&f.def, value, line),
            Err(e) => Err(e),
        }
    }
    
}
