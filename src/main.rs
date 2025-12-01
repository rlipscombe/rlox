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
    #[test]
    fn meh() {
        assert!(false)
    }
}
