#![allow(dead_code)]

#[path = "../src/ast.rs"]
mod ast;
#[path = "../src/bigint.rs"]
mod bigint;
#[path = "../src/builtin/mod.rs"]
mod builtin;
#[path = "../src/fast_hash.rs"]
mod fast_hash;
#[path = "../src/fastvm.rs"]
mod fastvm;
#[path = "../src/format.rs"]
mod format;
#[path = "../src/json.rs"]
mod json;
#[path = "../src/lexer.rs"]
mod lexer;
#[path = "../src/parser/mod.rs"]
mod parser;
#[path = "../src/regex.rs"]
mod regex;
#[path = "../src/runtime/mod.rs"]
mod runtime;
#[path = "../src/sym.rs"]
mod sym;
#[path = "../src/value/mod.rs"]
mod value;

#[path = "internals/bigint.rs"]
mod bigint_tests;
#[path = "internals/fastvm.rs"]
mod fastvm_tests;
#[path = "internals/lexer.rs"]
mod lexer_tests;
#[path = "internals/parser.rs"]
mod parser_tests;
#[path = "internals/runtime.rs"]
mod runtime_tests;
#[path = "internals/symbols.rs"]
mod symbol_tests;
#[path = "internals/values.rs"]
mod value_tests;
