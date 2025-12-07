use crate::ast::*;

pub fn evaluate(expr: Expression) -> Expression {
    match expr {
        Expression::Not(v) => {
            let v = evaluate(*v);
            match v {
                Expression::Bool(b) => Expression::Bool(!b),
                any => panic!("{:?}", any)
            }
        },
        Expression::Negate(v) => {
            let v = evaluate(*v);
            match v {
                Expression::Number(n) => Expression::Number(-n),
                any => panic!("{:?}", any)
            }
        },
        any => any
    }
}
