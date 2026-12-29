use crate::bigint::BigInt;
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::rc::Rc;

const MAX_DEPTH: usize = 64;

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ') | Some(b'\n') | Some(b'\r') | Some(b'\t')) {
            self.pos += 1;
        }
    }

    fn err(&self, msg: impl Into<String>) -> String {
        format!("{} at byte {}", msg.into(), self.pos)
    }

    fn expect_literal(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(self.err("invalid literal"))
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<Value, String> {
        todo!("parse, fusion!")
    }

    fn parse_array(&mut self, depth: usize) -> Result<Value, String> {
        todo!("parse array")
    }

    fn parse_object(&mut self, depth: usize) -> Result<Value, String> {
        todo!("parse obj")
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        todo!("parse hex4")
    }

    fn parse_string(&mut self) -> Result<String, String> {
        todo!("parse str")
    }

    fn parse_number(&mut self) -> Result<Value, String> {
        todo!("parse num")
    }
}