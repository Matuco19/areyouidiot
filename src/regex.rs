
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