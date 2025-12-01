use pl_0::codegen::CodeGen;
use pl_0::lexer::Lexer;
use pl_0::parser::Parser;

/// PL/0 Compiler Driver
///
/// This program combines the lexer, parser, and code generator into a single
/// compiler that can process PL/0 source code and produce P-machine code.
///
/// Usage: pl-0 <file> [options]
/// Options:
///   -l, --lex     Show lexer output only
///   -p, --parse   Show parser output only
///   -c, --code    Show generated code (default)
///   -a, --all     Show all stages
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("PL/0 Compiler");
        println!("Usage: pl-0 <file> [options]");
        println!("Options:");
        println!("  -l, --lex     Show lexer output only");
        println!("  -p, --parse   Show parser output only");
        println!("  -c, --code    Show generated code (default)");
        println!("  -a, --all     Show all stages");
        std::process::exit(1);
    }

    let filename = &args[1];
    let src = std::fs::read_to_string(filename).expect("Failed to read file");

    // Parse command line options
    let show_lex = args.iter().any(|a| a == "-l" || a == "--lex");
    let show_parse = args.iter().any(|a| a == "-p" || a == "--parse");
    let show_all = args.iter().any(|a| a == "-a" || a == "--all");
    let show_code =
        args.iter().any(|a| a == "-c" || a == "--code") || (!show_lex && !show_parse && !show_all);

    // Phase 1: Lexical Analysis
    println!("=== PL/0 Compiler ===");
    println!("Source file: {}\n", filename);

    let mut lexer = Lexer::new(&src);
    let tokens = match lexer.tokenize_all() {
        Ok(t) => t,
        Err(e) => {
            println!("Lexical Error at line {}, column {}:", e.line, e.column);
            println!("  {:?}: {}", e.kind, e.message);
            std::process::exit(1);
        }
    };

    if show_lex || show_all {
        println!("--- Lexer Output ---");
        println!("{:>10} {:>20}", "Token Type", "Lexeme");
        for token in &tokens {
            println!("{:>10} {:>20}", token.kind.code(), token.kind);
        }
        println!();
    }

    // Phase 2: Parsing
    let mut parser = Parser::new(tokens);
    let program = match parser.parse_program() {
        Ok(p) => p,
        Err(e) => {
            println!("Parse Error at line {}, column {}:", e.line, e.column);
            println!("  {}", e.message);
            std::process::exit(1);
        }
    };

    if show_parse || show_all {
        println!("--- Parser Output ---");
        println!("Program parsed successfully!");
        println!("AST: {:#?}", program);
        println!();
    }

    // Phase 3: Code Generation
    let mut codegen = CodeGen::new();
    let instructions = codegen.generate(&program);

    if show_code || show_all {
        println!("--- Generated P-Code ---");
        println!("{:>5} {:>5} {:>5} {:>5}", "Addr", "OP", "L", "M");
        for (addr, instr) in instructions.iter().enumerate() {
            println!(
                "{:>5} {:>5} {:>5} {:>5}",
                addr,
                instr.opcode(),
                instr.level(),
                instr.modifier()
            );
        }
        println!();
        println!("--- Assembly Format ---");
        for (addr, instr) in instructions.iter().enumerate() {
            println!("{:>4}: {}", addr, instr);
        }
    }

    println!("\nCompilation successful!");
}
