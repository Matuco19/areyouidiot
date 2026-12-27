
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