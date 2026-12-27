use crate::bigint::BigInt;
use crate::value::{Value, format_float};

const MAX_FORMAT_SIZE: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Align {
    Left,
    Right,
    Center,
    SignAware,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Plus,
    Minus,
    Space,
}

#[derive(Clone, Debug)]
pub struct FormatSpec {
    fill: Option<char>,
    align: Option<Align>,
    sign: Sign,
    alternate: bool,
    zero: bool,
    width: Option<usize>,
    grouping: Option<char>,
    precision: Option<usize>,
    ty: Option<char>,
}

impl FormatSpec {
    fn format_text(&self, text: &str) -> Result<String, String> {
        if self.sign != Sign::Minus {
            return Err("sign is not allowed for text formatting".into());
        }
        if self.alternate {
            return Err("'#' is not allowed for text formatting".into());
        }
        if self.grouping.is_some() {
            return Err("grouping is not allowed for text formatting".into());
        }
        if self.align == Some(Align::SignAware) {
            return Err("'=' alignment is not allowed for text formatting".into());
        }
        let mut out: String = match self.precision {
            Some(p) => text.chars().take(p).collect(),
            None => text.to_string(),
        };
        let width = self.width.unwrap_or(0);
        let len = out.chars().count();
        if len >= width {
            return Ok(out);
        }
        let pad = width - len;
        let zero = self.zero && self.align.is_none();
        let align = self.align.unwrap_or(if zero { Align::Right } else { Align::Left });
        let fill = if zero { '0' } else { self.fill.unwrap_or(' ') };
        let filled = |n: usize| -> String { std::iter::repeat(fill).take(n).collect() };
        match align {
            Align::Left => out.push_str(&filled(pad)),
            Align::Right => out = format!("{}{}", filled(pad), out),
            Align::Center => {
                let left = pad / 2;
                out = format!("{}{}{}", filled(left), out, filled(pad - left));
            }
            Align::SignAware => unreachable!(),
        }
        Ok(out)
    }

    fn scientific(&self, mag: f64, precision: usize, upper: bool) -> String {
        let raw = format!("{:.*e}", precision, mag);
        let (mant, exp) = raw.split_once('e').unwrap_or((&raw, "0"));
        let e: i32 = exp.parse().unwrap_or(0);
        let mut mant = mant.to_string();
        if self.alternate && !mant.contains('.') {
            mant.push('.');
        }
        format!(
            "{}{}{}{:02}",
            mant,
            if upper { 'E' } else { 'e' },
            if e < 0 { '-' } else { '+' },
            e.abs()
        )
    }

    fn fixed(&self, mag: f64, precision: usize) -> String {
        let mut s = format!("{:.*}", precision, mag);
        if self.alternate && !s.contains('.') {
            s.push('.');
        }
        s
    }

    fn assemble(&self, sign: &str, prefix: &str, body: &str, group_step: usize, allow_zero: bool) -> String {
        let int_end = body.find(|c: char| !c.is_ascii_digit()).unwrap_or(body.len());
        let (int_part, rest) = body.split_at(int_end);
        let grouped_int = if group_step > 0 && int_part.len() > group_step {
            group_digits(int_part, group_step, self.grouping.unwrap_or(','))
        } else {
            int_part.to_string()
        };
        let visible = format!("{}{}{}{}", sign, prefix, grouped_int, rest);
        let width = self.width.unwrap_or(0);
        let len = visible.chars().count();
        if len >= width {
            return visible;
        }
        let pad = width - len;
        let zero = self.zero && allow_zero && self.align.is_none();
        let align = match self.align {
            Some(a) => a,
            None if zero => Align::SignAware,
            None => Align::Right,
        };
        let fill = if zero { '0' } else { self.fill.unwrap_or(' ') };
        let filled = |n: usize| -> String { std::iter::repeat(fill).take(n).collect() };
        match align {
            Align::Left => format!("{}{}", visible, filled(pad)),
            Align::Right => format!("{}{}", filled(pad), visible),
            Align::Center => {
                let left = pad / 2;
                format!("{}{}{}", filled(left), visible, filled(pad - left))
            }
            Align::SignAware => format!("{}{}{}{}{}", sign, prefix, filled(pad), grouped_int, rest),
        }
    }

    fn general(&self, mag: f64, precision: usize, upper: bool) -> String {
        let raw = format!("{:.*e}", precision - 1, mag);
        let (mant, exp) = raw.split_once('e').unwrap_or((&raw, "0"));
        let e: i32 = exp.parse().unwrap_or(0);
        if e < -4 || e >= precision as i32 {
            let mut mant = mant.to_string();
            if self.alternate {
                if !mant.contains('.') {
                    mant.push('.');
                }
            } else if mant.contains('.') {
                mant = mant.trim_end_matches('0').trim_end_matches('.').to_string();
            }
            format!(
                "{}{}{}{:02}",
                mant,
                if upper { 'E' } else { 'e' },
                if e < 0 { '-' } else { '+' },
                e.abs()
            )
        } else {
            let decimals = (precision as i32 - 1 - e).max(0) as usize;
            let mut s = format!("{:.*}", decimals, mag);
            if self.alternate {
                if !s.contains('.') {
                    s.push('.');
                }
            } else if s.contains('.') {
                s = s.trim_end_matches('0').trim_end_matches('.').to_string();
            }
            s
        }
    }

    fn sign_prefix(&self) -> String {
        match self.sign {
            Sign::Plus => "+".to_string(),
            Sign::Space => " ".to_string(),
            Sign::Minus => String::new(),
        }
    }

    fn format_float(&self, value: &Value) -> Result<String, String> {
        let f = match value {
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            _ => value
                .as_f64()
                .ok_or_else(|| {
                    format!(
                        "format code '{}' requires a number, got '{}'",
                        self.ty.unwrap_or('f'),
                        value.type_name()
                    )
                })?,
        };
        let ty = self.ty;
        let upper = matches!(ty, Some('F' | 'E' | 'G'));
        if f.is_nan() || f.is_infinite() {
            let text = if f.is_nan() {
                if upper {
                    "NAN"
                } else {
                    "nan"
                }
            } else if upper {
                "INF"
            } else {
                "inf"
            };
            let negative = f.is_infinite() && f.is_sign_negative();
            let sign = if negative { "-".to_string() } else { self.sign_prefix() };
            return Ok(self.assemble(&sign, "", text, 0, false));
        }
        let negative = f.is_sign_negative();
        let mag = f.abs();
        let sign = if negative { "-".to_string() } else { self.sign_prefix() };
        let body = match ty {
            None => match self.precision {
                Some(p) => self.fixed(mag, p),
                None => format_float(mag),
            },
            Some('f' | 'F') => self.fixed(mag, self.precision.unwrap_or(6)),
            Some('%') => {
                let mut s = self.fixed(mag * 100.0, self.precision.unwrap_or(6));
                s.push('%');
                s
            }
            Some('e' | 'E') => self.scientific(mag, self.precision.unwrap_or(6), upper),
            Some('g' | 'G') => self.general(mag, self.precision.unwrap_or(6).max(1), upper),
            Some(code) => return Err(format!("format code '{}' is not a numeric format", code)),
        };
        let group_step = if self.grouping.is_some() { 3 } else { 0 };
        Ok(self.assemble(&sign, "", &body, group_step, true))
    }

    fn format_int(&self, value: &Value) -> Result<String, String> {
        if self.precision.is_some() {
            return Err("precision is not allowed for integer formats".into());
        }
        let code = self.ty.unwrap_or('d');
        let (negative, decimal) = match value {
            Value::Int(i) => (*i < 0, i.unsigned_abs().to_string()),
            Value::Bool(b) => (false, if *b { "1".to_string() } else { "0".to_string() }),
            Value::Big(b) => {
                let s = b.to_string();
                match s.strip_prefix('-') {
                    Some(rest) => (true, rest.to_string()),
                    None => (false, s),
                }
            }
            other => {
                return Err(format!(
                    "format code '{}' requires an integer, got '{}'",
                    code,
                    other.type_name()
                ))
            }
        };
        let base = match code {
            'x' | 'X' => 16,
            'o' => 8,
            'b' => 2,
            _ => 10,
        };
        let digits = if base == 10 {
            decimal
        } else if let Value::Big(b) = value {
            big_to_radix(b, base, code == 'X')
        } else {
            let n: u128 = decimal
                .parse()
                .map_err(|_| "integer is too large to format".to_string())?;
            match code {
                'X' => format!("{:X}", n),
                'x' => format!("{:x}", n),
                'o' => format!("{:o}", n),
                'b' => format!("{:b}", n),
                _ => unreachable!(),
            }
        };
        let prefix = match (code, self.alternate) {
            ('x', true) => "0x",
            ('X', true) => "0X",
            ('o', true) => "0o",
            ('b', true) => "0b",
            _ => "",
        };
        let sign = if negative { "-".to_string() } else { self.sign_prefix() };
        let group_step = match self.grouping {
            None => 0,
            Some(_) if base == 10 => 3,
            Some('_') => 4,
            Some(_) => return Err("',' grouping is not allowed for non-decimal integer formats".into()),
        };
        Ok(self.assemble(&sign, prefix, &digits, group_step, true))
    }

    pub fn format(&self, value: &Value) -> Result<String, String> {
        match self.ty {
            Some('d' | 'x' | 'X' | 'o' | 'b') => self.format_int(value),
            Some('f' | 'F' | 'e' | 'E' | 'g' | 'G' | '%') => self.format_float(value),
            Some('s') => self.format_text(&value.display()),
            Some(code) => Err(format!("unknown format code '{}'", code)),
            None => match value {
                Value::Int(_) | Value::Big(_) => self.format_int(value),
                Value::Float(_) => self.format_float(value),
                _ => self.format_text(&value.display()),
            },
        }
    }

    pub fn parse(input: &str) -> Result<FormatSpec, String> {
        let chars: Vec<char> = input.chars().collect();
        let mut spec = FormatSpec {
            fill: None,
            align: None,
            sign: Sign::Minus,
            alternate: false,
            zero: false,
            width: None,
            grouping: None,
            precision: None,
            ty: None,
        };
        let mut i = 0;

        if chars.len() >= 2 {
            if let Some(a) = align_of(chars[1]) {
                spec.fill = Some(chars[0]);
                spec.align = Some(a);
                i = 2;
            }
        }
        if spec.align.is_none() && i < chars.len() {
            if let Some(a) = align_of(chars[i]) {
                spec.align = Some(a);
                i += 1;
            }
        }
        if i < chars.len() {
            match chars[i] {
                '+' => {
                    spec.sign = Sign::Plus;
                    i += 1;
                }
                '-' => {
                    spec.sign = Sign::Minus;
                    i += 1;
                }
                ' ' => {
                    spec.sign = Sign::Space;
                    i += 1;
                }
                _ => {}
            }
        }
        if i < chars.len() && chars[i] == '#' {
            spec.alternate = true;
            i += 1;
        }
        if i < chars.len() && chars[i] == '0' {
            spec.zero = true;
            i += 1;
        }
        let width_start = i;
        let mut width = 0usize;
        while i < chars.len() && chars[i].is_ascii_digit() {
            width = width.saturating_mul(10).saturating_add((chars[i] as u8 - b'0') as usize);
            i += 1;
        }
        if i > width_start {
            if width > MAX_FORMAT_SIZE {
                return Err(format!("format width is too large (limit {})", MAX_FORMAT_SIZE));
            }
            spec.width = Some(width);
        }
        if i < chars.len() && (chars[i] == ',' || chars[i] == '_') {
            spec.grouping = Some(chars[i]);
            i += 1;
        }
        if i < chars.len() && chars[i] == '.' {
            i += 1;
            let prec_start = i;
            let mut prec = 0usize;
            while i < chars.len() && chars[i].is_ascii_digit() {
                prec = prec.saturating_mul(10).saturating_add((chars[i] as u8 - b'0') as usize);
                i += 1;
            }
            if i == prec_start {
                return Err("precision expected after '.'".into());
            }
            if prec > MAX_FORMAT_SIZE {
                return Err(format!("format precision is too large (limit {})", MAX_FORMAT_SIZE));
            }
            spec.precision = Some(prec);
        }
        if i < chars.len() {
            if i + 1 != chars.len() {
                return Err(format!("unexpected '{}'", chars[i]));
            }
            let t = chars[i];
            if !matches!(t, 'f' | 'F' | 'e' | 'E' | 'g' | 'G' | 'd' | 'x' | 'X' | 'o' | 'b' | 's' | '%') {
                return Err(format!("unknown format code '{}'", t));
            }
            spec.ty = Some(t);
            i += 1;
        }
        debug_assert_eq!(i, chars.len());
        Ok(spec)
    }

}

fn align_of(c: char) -> Option<Align> {
    match c {
        '<' => Some(Align::Left),
        '>' => Some(Align::Right),
        '^' => Some(Align::Center),
        '=' => Some(Align::SignAware),
        _ => None,
    }
}

fn group_digits(digits: &str, step: usize, sep: char) -> String {
    if digits.len() <= step {
        return digits.to_string();
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / step);
    let first = digits.len() % step;
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (i as isize - first as isize).rem_euclid(step as isize) == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

fn big_to_radix(n: &BigInt, base: u32, upper: bool) -> String {
    let mut cur = n.abs();
    let divisor = BigInt::from_i64(base as i64);
    let mut out: Vec<u8> = Vec::new();
    while !cur.is_zero() {
        let Some((q, r)) = cur.div_mod_trunc(&divisor) else {
            break;
        };
        let d = r.to_i64().unwrap_or(0) as u8;
        out.push(if d < 10 {
            b'0' + d
        } else {
            (if upper { b'A' } else { b'a' }) + (d - 10)
        });
        cur = q;
    }
    if out.is_empty() {
        return "0".to_string();
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_else(|_| "0".to_string())
}