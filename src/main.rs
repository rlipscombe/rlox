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

    #[test]
    fn positive_numbers() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(parser.parse("0").unwrap(), Primary::Number(0f64));
        assert_eq!(parser.parse("42").unwrap(), Primary::Number(42f64));
        assert_eq!(parser.parse("12.34").unwrap(), Primary::Number(12.34));
    }

    #[test]
    fn not_numbers() {
        let parser = lox::PrimaryParser::new();
        assert!(parser.parse(".0").is_err());
        assert!(parser.parse("0.").is_err());
    }

    #[test]
    fn strings() {
        let parser = lox::PrimaryParser::new();
        assert_eq!(parser.parse(r#""""#).unwrap(), Primary::String(""));
        assert_eq!(parser.parse(r#""hello""#).unwrap(), Primary::String("hello"));
    }
}
