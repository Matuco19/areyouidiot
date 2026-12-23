use crate::ast::{StmtKind, TypeAnn};
use crate::parser::{parse_embedded_expr, parse_program_all};

#[test]
fn parser_builds_statements_and_resolves_types() {
    let program = parse_program_all(
        "fn:add(a:i64, b:i64 = 2) [i64] [ return a + b ]\nresult = add(5)\n",
        1,
    )
    .unwrap();
    assert_eq!(program.len(), 2);
    assert!(matches!(&program[0].kind, StmtKind::FnDecl(_)));
    assert!(matches!(&program[1].kind, StmtKind::Assign { .. }));
    assert!(matches!(TypeAnn::parse("i64"), TypeAnn::I64));
}

#[test]
fn parser_reports_multiple_errors_and_incomplete_blocks() {
    let errors = parse_program_all("x =\ny =\n", 3).unwrap_err();
    assert!(!errors.is_empty());
    assert!(errors.iter().all(|error| error.line >= 3));

    let errors = parse_program_all("if[true][ print(1)\n", 1).unwrap_err();
    assert!(errors.iter().any(|error| error.incomplete));
}

#[test]
fn embedded_expression_parser_rejects_trailing_tokens() {
    let error = parse_embedded_expr("1 + 2 trailing", 3).unwrap_err();
    assert!(error.msg.contains("unexpected"));
    assert_eq!(error.line, 3);
}
