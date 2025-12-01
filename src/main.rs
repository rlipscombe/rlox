use lalrpop_util::lalrpop_mod;

lalrpop_mod!(lox);

fn main() {
    let parser = lox::BoolParser::new();

    println!("{:?}", parser.parse("true"));
    println!("{:?}", parser.parse("false"));
}
