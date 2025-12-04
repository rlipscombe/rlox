#[derive(Debug, PartialEq)]
pub enum Primary<'input> {
    Nil,
    Bool(bool),
    Number(f64),
    String(&'input str)
}
