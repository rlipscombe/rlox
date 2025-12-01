use lalrpop_util::lalrpop_mod;

lalrpop_mod!(lox);

mod ast;

fn main() {
    let parser = lox::PrimaryParser::new();

    println!("{:?}", parser.parse("true"));
    println!("{:?}", parser.parse("false"));
}

#[cfg(test)]
mod tests {
    use crate::*;
    use crate::ast::*;

    #[test]
    fn true_() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(Primary::Bool(true), parser.parse("true").unwrap());
    }

    #[test]
    fn false_() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(Primary::Bool(false), parser.parse("false").unwrap());
    }

    #[test]
    fn nil() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(Primary::Nil, parser.parse("nil").unwrap());
    }
}
