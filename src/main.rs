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
        assert_eq!(parser.parse("true").unwrap(), Primary::Bool(true));
    }

    #[test]
    fn false_() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(parser.parse("false").unwrap(), Primary::Bool(false));
    }

    #[test]
    fn nil() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(parser.parse("nil").unwrap(), Primary::Nil);
    }
}
