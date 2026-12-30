use self::describe::describe;
use self::resolve::resolve_program;
use crate::ast::{Expr, Stmt};
use crate::lexer::{lex, Token, TokenKind};

mod describe;
mod expr;
mod resolve;
mod stmt;

#[derive(Clone, Debug)]
pub struct ParseError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
    pub incomplete: bool,
}
struct Parser {
    toks: Vec<Token>,
    pos: usize,
    group_depth: usize,
    errors: Vec<ParseError>,
}

impl Parser {
    fn peek_token(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek_token().kind
    }

    #[inline]
    fn bump(&mut self) {
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.bump();
        }
    }

    fn peek_kind_at(&self, off: usize) -> &TokenKind {
        let idx = (self.pos + off).min(self.toks.len() - 1);
        &self.toks[idx].kind
    }

    fn line(&self) -> usize {
        self.peek_token().line
    }

    fn at_end(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn describe_here(&self) -> String {
        describe(self.peek_kind())
    }

    fn err_here(&self, msg: impl Into<String>) -> ParseError {
        ParseError {
            msg: msg.into(),
            line: self.line(),
            col: self.peek_token().col,
            incomplete: self.at_end(),
        }
    }

    fn expect(&mut self, kind: &TokenKind, what: &str) -> Result<(), ParseError> {
        if self.peek_kind() == kind {
            self.bump();
            Ok(())
        } else {
            Err(self.err_here(format!("expected {}, found {}", what, self.describe_here())))
        }
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.peek_kind() == kind {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<String, ParseError> {
        let ident = match self.peek_kind() {
            TokenKind::Ident(s) => Some(s.clone()),
            _ => None,
        };
        if let Some(s) = ident {
            self.bump();
            Ok(s)
        } else {
            Err(self.err_here(format!("expected {}, found {}", what, self.describe_here())))
        }
    }

    fn err_at(&self, line: usize, msg: impl Into<String>) -> ParseError {
        ParseError {
            msg: msg.into(),
            line,
            col: self.peek_token().col,
            incomplete: false,
        }
    }

    fn skip_seps(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.bump();
        }
    }

    fn skip_group_nl(&mut self) {
        if self.group_depth > 0 {
            self.skip_newlines();
        }
    }

    fn property_name(&mut self) -> Result<String, ParseError> {
        let name = match self.peek_kind() {
            TokenKind::Ident(s) => s.clone(),
            TokenKind::Import => "import".to_string(),
            TokenKind::As => "as".to_string(),
            TokenKind::If => "if".to_string(),
            TokenKind::Elif => "elif".to_string(),
            TokenKind::Else => "else".to_string(),
            TokenKind::For => "for".to_string(),
            TokenKind::In => "in".to_string(),
            TokenKind::While => "while".to_string(),
            TokenKind::Unless => "unless".to_string(),
            TokenKind::Try => "try".to_string(),
            TokenKind::Catch => "catch".to_string(),
            TokenKind::Finally => "finally".to_string(),
            TokenKind::Fn => "fn".to_string(),
            TokenKind::Class => "class".to_string(),
            TokenKind::Return => "return".to_string(),
            TokenKind::Break => "break".to_string(),
            TokenKind::Continue => "continue".to_string(),
            TokenKind::True => "true".to_string(),
            TokenKind::False => "false".to_string(),
            TokenKind::Null => "null".to_string(),
            TokenKind::And => "and".to_string(),
            TokenKind::Or => "or".to_string(),
            TokenKind::Not => "not".to_string(),
            TokenKind::Match => "match".to_string(),
            _ => {
                return Err(self.err_here(format!(
                    "expected property name after '.', found {}",
                    self.describe_here()
                )))
            }
        };
        self.bump();
        Ok(name)
    }
}

pub fn parse_embedded_expr(src: &str, start_line: usize) -> Result<Expr, ParseError> {
    let tokens = lex(src, start_line).map_err(|e| ParseError {
        msg: e.msg,
        line: e.line,
        col: e.col,
        incomplete: e.incomplete,
    })?;
    let mut p = Parser {
        toks: tokens,
        pos: 0,
        group_depth: 1,
        errors: Vec::new(),
    };
    p.skip_newlines();
    let e = p.parse_expr()?;
    p.skip_newlines();
    if !matches!(p.peek_kind(), TokenKind::Eof) {
        return Err(p.err_here(format!(
            "unexpected {} in string interpolation",
            p.describe_here()
        )));
    }
    Ok(e)
}

pub fn parse_program_all(src: &str, start_line: usize) -> Result<Vec<Stmt>, Vec<ParseError>> {
    let tokens = lex(src, start_line).map_err(|e| {
        vec![ParseError {
            msg: e.msg,
            line: e.line,
            col: e.col,
            incomplete: e.incomplete,
        }]
    })?;
    let mut p = Parser {
        toks: tokens,
        pos: 0,
        group_depth: 0,
        errors: Vec::new(),
    };
    let mut stmts = p.parse_program_root();
    if p.errors.is_empty() {
        resolve_program(&mut stmts);
        Ok(stmts)
    } else {
        Err(p.errors)
    }
}
