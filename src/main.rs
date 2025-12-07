use lalrpop_util::lalrpop_mod;

lalrpop_mod!(lox);

mod ast;
mod evaluate;

fn main() {
    let parser = lox::ExpressionParser::new();

    println!("{:?}", parser.parse("true"));
    println!("{:?}", parser.parse("false"));
}

#[cfg(test)]
mod tests {
    use crate::ast::*;
    use crate::evaluate::*;
    use crate::*;

    #[test]
    fn true_() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(parser.parse("true").unwrap(), Expression::Bool(true));
    }

    #[test]
    fn false_() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(parser.parse("false").unwrap(), Expression::Bool(false));
    }

    #[test]
    fn nil() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(parser.parse("nil").unwrap(), Expression::Nil);
    }

    #[test]
    fn positive_numbers() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(parser.parse("0").unwrap(), Expression::Number(0f64));
        assert_eq!(parser.parse("42").unwrap(), Expression::Number(42f64));
        assert_eq!(parser.parse("12.34").unwrap(), Expression::Number(12.34));
    }

    #[test]
    fn not_numbers() {
        let parser = lox::ExpressionParser::new();
        assert!(parser.parse(".0").is_err());
        assert!(parser.parse("0.").is_err());
    }

    #[test]
    fn strings() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(parser.parse(r#""""#).unwrap(), Expression::String(""));
        assert_eq!(
            parser.parse(r#""hello""#).unwrap(),
            Expression::String("hello")
        );
    }

    #[test]
    fn not() {
        let parser = lox::ExpressionParser::new();
        assert_eq!(
            parser.parse("!false").unwrap(),
            Expression::Not(Box::new(Expression::Bool(false)))
        );
        assert_eq!(
            parser.parse("!true").unwrap(),
            Expression::Not(Box::new(Expression::Bool(true)))
        );
    }

    #[test]
    fn eval_not_false() {
        let parser = lox::ExpressionParser::new();
        let expr = parser.parse("!false").unwrap();
        assert_eq!(evaluate(expr), Expression::Bool(true));
    }

    #[test]
    fn eval_not_true() {
        let parser = lox::ExpressionParser::new();
        let expr = parser.parse("!true").unwrap();
        assert_eq!(evaluate(expr), Expression::Bool(false));
    }

    #[test]
    fn eval_not_not_true() {
        let parser = lox::ExpressionParser::new();
        let expr = parser.parse("!!true").unwrap();
        assert_eq!(evaluate(expr), Expression::Bool(true));
    }

    #[test]
    fn negation() {
        let parser = lox::ExpressionParser::new();
        let expr = parser.parse("-42").unwrap();
        assert_eq!(expr, Expression::Negate(Box::new(Expression::Number(42.0))));
        assert_eq!(evaluate(expr), Expression::Number(-42.0));
    }
}
