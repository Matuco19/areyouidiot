use crate::lexer::{lex, TokenKind};

#[test]
fn token_stream_preserves_locations_gluing_and_comments() {
    let tokens = lex("arr[0] = value !# ignored\nnext", 4).unwrap();
    assert!(matches!(&tokens[0].kind, TokenKind::Ident(name) if name == "arr"));
    assert!(
        tokens[1].glued,
        "index bracket should touch the indexed value"
    );
    assert_eq!((tokens[0].line, tokens[0].col), (4, 1));
    assert!(matches!(&tokens[6].kind, TokenKind::Newline));
    assert_eq!((tokens[7].line, tokens[7].col), (5, 1));
    assert!(matches!(&tokens.last().unwrap().kind, TokenKind::Eof));
}

#[test]
fn strings_emit_interpolation_segments_and_decode_escapes() {
    let tokens = lex("\"v=${item}\\n\"", 1).unwrap();
    match &tokens[0].kind {
        TokenKind::Str(parts) => {
            assert_eq!(parts.len(), 3);
            assert_eq!(parts[0], crate::lexer::StrSeg::Lit("v=".into()));
            assert_eq!(
                parts[1],
                crate::lexer::StrSeg::Expr {
                    src: "item".into(),
                    spec: None
                }
            );
            assert_eq!(parts[2], crate::lexer::StrSeg::Lit("\n".into()));
        }
        other => panic!("expected string token, got {other:?}"),
    }
}

#[test]
fn malformed_literals_report_locations_and_incomplete_state() {
    let bad_number = lex("0b102", 2).unwrap_err();
    assert!(bad_number.msg.contains("invalid digit"));
    assert_eq!((bad_number.line, bad_number.col), (2, 5));
    assert!(!bad_number.incomplete);

    let unfinished = lex("\"unfinished", 8).unwrap_err();
    assert!(unfinished.incomplete);
    assert_eq!(unfinished.line, 8);
}
