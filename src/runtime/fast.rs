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
    
}
