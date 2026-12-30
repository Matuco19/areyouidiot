//! extremely wip
#[derive(Clone, Copy, Default, Debug)]
struct Flags {
    case_insensitive: bool,
    multiline: bool,
    dot_all: bool,
}

#[derive(Clone, Copy, Debug)]
enum Anchor {
    Start { multiline: bool },
    End { multiline: bool },
    AbsStart,
    AbsEnd,
    WordBoundary,
    NotWordBoundary,
}

#[inline]
fn next_char(text: &str, pos: usize) -> Option<char> {
    text.get(pos..).and_then(|rest| rest.chars().next())
}

#[inline]
fn prev_char(text: &str, pos: usize) -> Option<char> {
    text.get(..pos).and_then(|head| head.chars().next_back())
}

#[inline]
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[inline]
fn is_word_before(text: &str, pos: usize) -> bool {
    prev_char(text, pos).map_or(false, is_word_char)
}

#[inline]
fn is_word_at(text: &str, pos: usize) -> bool {
    next_char(text, pos).map_or(false, is_word_char)
}

impl Anchor {
    fn matches(&self, text: &str, pos: usize) -> bool {
        match self {
            Anchor::Start { multiline } => {
                pos == 0 || (*multiline && prev_char(text, pos) == Some('\n'))
            }
            Anchor::End { multiline } => {
                pos == text.len() || (*multiline && next_char(text, pos) == Some('\n'))
            }
            Anchor::AbsStart => pos == 0,
            Anchor::AbsEnd => pos == text.len(),
            Anchor::WordBoundary => is_word_before(text, pos) != is_word_at(text, pos),
            Anchor::NotWordBoundary => is_word_before(text, pos) == is_word_at(text, pos),
        }
    }
}
