//! parser and serializer (RFC 8259 subset)
use crate::bigint::BigInt;
use crate::runtime::{ExecResult, Runtime};
use crate::value::*;
use std::fs;
use std::rc::Rc;

const MAX_DEPTH: usize = 128;

pub fn json_parse_builtin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    if args.len() != 1 {
        return Err(rt.fail(format!(
            "json.parse() takes exactly 1 argument, got {}",
            args.len()
        )));
    }
    let text = match &args[0] {
        Value::Str(s) => s.clone(),
        other => {
            return Err(rt.fail(format!(
                "json.parse() expects a string, got '{}'",
                other.type_name()
            )))
        }
    };
    parse_json(rt, &text)
}

fn indent_option(
    rt: &Runtime,
    arg: Option<&Value>,
    func: &str,
    position: &str,
) -> ExecResult<Option<usize>> {
    match arg {
        None | Some(Value::Null) | Some(Value::Bool(false)) => Ok(None),
        Some(Value::Bool(true)) => Ok(Some(2usize)),
        Some(Value::Int(n)) if *n > 0 => Ok(Some((*n as usize).min(16))),
        Some(Value::Int(_)) => Ok(None),
        Some(other) => Err(rt.fail(format!(
            "{}() {} argument must be a bool or indentation integer, got '{}'",
            func,
            position,
            other.type_name()
        ))),
    }
}

pub fn json_stringify_builtin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    if args.is_empty() || args.len() > 2 {
        return Err(rt.fail(format!(
            "json.stringify() takes 1 or 2 arguments, got {}",
            args.len()
        )));
    }
    let indent = indent_option(rt, args.get(1), "json.stringify", "second")?;
    let mut out = String::new();
    stringify_value(rt, &args[0], indent, 0, 0, &mut out)?;
    Ok(Value::str(out))
}

pub fn json_dump_builtin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    if args.len() < 2 || args.len() > 3 {
        return Err(rt.fail(format!(
            "json.dump() takes 2 or 3 arguments, got {}",
            args.len()
        )));
    }
    let path = match &args[1] {
        Value::Str(s) => s.clone(),
        other => {
            return Err(rt.fail(format!(
                "json.dump() path must be a string, got '{}'",
                other.type_name()
            )))
        }
    };
    let indent = indent_option(rt, args.get(2), "json.dump", "third")?;
    let mut out = String::with_capacity(64);
    stringify_value(rt, &args[0], indent, 0, 0, &mut out)?;
    fs::write(&*path, out.as_bytes())
        .map_err(|e| rt.fail(format!("json.dump('{}'): {}", path, e)))?;
    Ok(Value::Null)
}

pub fn json_load_builtin(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    if args.len() != 1 {
        return Err(rt.fail(format!(
            "json.load() takes exactly 1 argument, got {}",
            args.len()
        )));
    }
    let path = match &args[0] {
        Value::Str(s) => s.clone(),
        other => {
            return Err(rt.fail(format!(
                "json.load() path must be a string, got '{}'",
                other.type_name()
            )))
        }
    };
    let text =
        fs::read_to_string(&*path).map_err(|e| rt.fail(format!("json.load('{}'): {}", path, e)))?;
    parse_json_named(rt, &text, "json.load()")
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(
            self.peek(),
            Some(b' ') | Some(b'\n') | Some(b'\r') | Some(b'\t')
        ) {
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
        if depth > MAX_DEPTH {
            return Err(self.err("nesting is too deep (limit 128)"));
        }
        self.skip_ws();
        match self.peek() {
            None => Err(self.err("unexpected end of input")),
            Some(b'{') => self.parse_object(depth),
            Some(b'[') => self.parse_array(depth),
            Some(b'"') => Ok(Value::str(self.parse_string()?)),
            Some(b't') => {
                self.expect_literal(b"true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.expect_literal(b"false")?;
                Ok(Value::Bool(false))
            }
            Some(b'n') => {
                self.expect_literal(b"null")?;
                Ok(Value::Null)
            }
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(self.err(format!("unexpected character '{}'", c as char))),
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<Value, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::array(items));
        }
        loop {
            items.push(self.parse_value(depth + 1)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.err("expected ',' or ']' in array")),
            }
        }
        Ok(Value::array(items))
    }

    fn parse_object(&mut self, depth: usize) -> Result<Value, String> {
        self.pos += 1;
        let mut dict = Dict::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::dict(dict));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected string key in object"));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err("expected ':' after object key"));
            }
            self.pos += 1;
            let value = self.parse_value(depth + 1)?;
            dict.insert(Key::Str(Rc::from(key)), value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.err("expected ',' or '}' in object")),
            }
        }
        Ok(Value::dict(dict))
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err(self.err("incomplete \\u escape"));
        }
        let mut v = 0u16;
        for _ in 0..4 {
            let b = self.bytes[self.pos];
            self.pos += 1;
            let d = (b as char)
                .to_digit(16)
                .ok_or_else(|| self.err("invalid \\u escape"))? as u16;
            v = v * 16 + d;
        }
        Ok(v)
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let Some(b) = self.peek() else {
                return Err(self.err("unterminated string"));
            };
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(esc) = self.peek() else {
                        return Err(self.err("unterminated escape sequence"));
                    };
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            let code = if (0xD800..=0xDBFF).contains(&hi) {
                                if self.peek() != Some(b'\\')
                                    || self.bytes.get(self.pos + 1) != Some(&b'u')
                                {
                                    return Err(self.err("unpaired high surrogate in \\u escape"));
                                }
                                self.pos += 2;
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err(self.err("invalid low surrogate in \\u escape"));
                                }
                                0x10000 + (((hi as u32) - 0xD800) << 10) + ((lo as u32) - 0xDC00)
                            } else if (0xDC00..=0xDFFF).contains(&hi) {
                                return Err(self.err("unpaired low surrogate in \\u escape"));
                            } else {
                                hi as u32
                            };
                            let ch = char::from_u32(code)
                                .ok_or_else(|| self.err("invalid unicode code point"))?;
                            out.push(ch);
                        }
                        _ => return Err(self.err("invalid escape sequence")),
                    }
                }
                0x00..=0x1F => return Err(self.err("unescaped control character in string")),
                0x20..=0x7F => out.push(b as char),
                _ => {
                    // multi-byte UTF-8 seq
                    let start = self.pos - 1;
                    let s = std::str::from_utf8(&self.bytes[start..])
                        .map_err(|_| self.err("invalid UTF-8 in string"))?;
                    let ch = s
                        .chars()
                        .next()
                        .ok_or_else(|| self.err("invalid UTF-8 in string"))?;
                    out.push(ch);
                    self.pos = start + ch.len_utf8();
                }
            }
        }
    }

    fn parse_number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(self.err("leading zeros are not allowed in JSON numbers"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.err("invalid number")),
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("expected digits after decimal point"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("expected digits in exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.err("invalid number"))?;
        if is_float {
            let f: f64 = text
                .parse()
                .map_err(|_| self.err("invalid floating point number"))?;
            if !f.is_finite() {
                return Err(self.err("number is out of range for a float"));
            }
            Ok(Value::Float(f))
        } else if let Ok(i) = text.parse::<i64>() {
            Ok(Value::Int(i))
        } else {
            BigInt::parse_dec(text)
                .map(|b| Value::Big(Rc::new(b)))
                .ok_or_else(|| self.err("invalid integer"))
        }
    }
}

fn escape_json_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn parse_json(rt: &Runtime, text: &str) -> ExecResult<Value> {
    parse_json_named(rt, text, "json.parse()")
}

fn parse_json_named(rt: &Runtime, text: &str, label: &str) -> ExecResult<Value> {
    let mut p = JsonParser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let v = p
        .parse_value(0)
        .map_err(|e| rt.fail(format!("{}: {}", label, e)))?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(rt.fail(format!("{}: trailing data at byte {}", label, p.pos)));
    }
    Ok(v)
}

fn push_indent(out: &mut String, indent: Option<usize>, level: usize) {
    if let Some(n) = indent {
        out.push('\n');
        for _ in 0..n * level {
            out.push(' ');
        }
    }
}

fn stringify_value(
    rt: &Runtime,
    v: &Value,
    indent: Option<usize>,
    level: usize,
    depth: usize,
    out: &mut String,
) -> ExecResult<()> {
    if depth > MAX_DEPTH {
        return Err(
            rt.fail("json.stringify(): value is too deeply nested or contains a cycle (limit 128)")
        );
    }
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => {
            use std::fmt::Write as _;
            let _ = write!(out, "{}", i);
        }
        Value::Big(b) => {
            use std::fmt::Write as _;
            let _ = write!(out, "{}", b);
        }
        Value::Float(f) => {
            if !f.is_finite() {
                return Err(
                    rt.fail("json.stringify(): NaN and Infinity are not valid JSON numbers")
                );
            }
            use std::fmt::Write as _;
            let _ = write!(out, "{}", f);
        }
        Value::Str(s) => escape_json_string(s, out),
        Value::Array(a) => {
            let items = a.borrow();
            if items.is_empty() {
                out.push_str("[]");
                return Ok(());
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                push_indent(out, indent, level + 1);
                stringify_value(rt, item, indent, level + 1, depth + 1, out)?;
            }
            push_indent(out, indent, level);
            out.push(']');
        }
        Value::Dict(d) => {
            let dict = d.borrow();
            if dict.is_empty() {
                out.push_str("{}");
                return Ok(());
            }
            out.push('{');
            for (i, (k, val)) in dict.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                push_indent(out, indent, level + 1);
                let key_text = match k {
                    Key::Str(s) => s.to_string(),
                    other => key_to_value(other).display(),
                };
                escape_json_string(&key_text, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                stringify_value(rt, val, indent, level + 1, depth + 1, out)?;
            }
            push_indent(out, indent, level);
            out.push('}');
        }
        other => {
            return Err(rt.fail(format!(
                "json.stringify(): '{}' object is not JSON serializable",
                other.type_name()
            )))
        }
    }
    Ok(())
}
