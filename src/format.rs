use crate::bigint::BigInt;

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