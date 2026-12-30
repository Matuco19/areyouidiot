use crate::ast::{BinOp, StmtKind};
use crate::fastvm::{compile_function, Op};
use crate::parser::parse_program_all;

#[test]
fn compiler_fuses_parameter_and_constant_arithmetic_ops() {
    let statements = parse_program_all("fn:add_one(value)[ return value + 1 ]\n", 1).unwrap();
    let definition = match &statements[0].kind {
        StmtKind::FnDecl(definition) => definition,
        _ => panic!("expected function declaration"),
    };
    let code = compile_function(definition).expect("simple function should compile");
    assert!(code.simple_params);
    assert!(code.ops.iter().any(|instruction| matches!(
        &instruction.op,
        Op::BinarySlotInt {
            slot: 0,
            imm: 1,
            op: BinOp::Add
        }
    )));
    assert!(code
        .ops
        .iter()
        .any(|instruction| matches!(&instruction.op, Op::Return)));
}

#[test]
fn compiler_declines_unsupported_function_shapes() {
    let statements = parse_program_all("fn:make()[ return fn(x)[ return x ] ]\n", 1).unwrap();
    let definition = match &statements[0].kind {
        StmtKind::FnDecl(definition) => definition,
        _ => panic!("expected function declaration"),
    };
    assert!(compile_function(definition).is_none());
}
