#[derive(Debug, PartialEq)]
pub enum Expression<'input> {
    Nil,
    Bool(bool),
    Number(f64),
    String(&'input str),
    Not(Box<Expression<'input>>),
    Negate(Box<Expression<'input>>),
}
