/// still wip

#[derive(Clone, Debug, PartialEq)]
pub enum StrSeg {
    Lit(String),
    Expr(String),
}