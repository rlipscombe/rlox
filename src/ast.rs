#[derive(Debug, PartialEq)]
pub enum Expression<'input> {
    Nil,
    Bool(bool),
    Number(f64),
    String(&'input str)
}
