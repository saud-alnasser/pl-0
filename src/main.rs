use pl_0::{lexer::Lexer, parser::Parser};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: pl-0 <file>");
        std::process::exit(1);
    }

    let src = std::fs::read_to_string(&args[1]).expect("Failed to read file");

    let mut lexer = Lexer::new(&src);

    let tokens = lexer.tokenize_all().expect("Failed to tokenize");

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program().expect("Failed to parse");

    println!("{:#?}", program);
}
