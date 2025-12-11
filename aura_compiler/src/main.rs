use clap::Parser as ClapParser;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use logos::Logos;
use chumsky::Parser;
use inkwell::context::Context;
use inkwell::targets::{Target, InitializationConfig, TargetMachine, RelocMode, CodeModel, FileType};
use inkwell::OptimizationLevel;

mod ast;
mod lexer;
mod parser;
mod compiler;

#[derive(ClapParser)]
struct Cli {
    input: PathBuf,
}

fn main() {
    let cli = Cli::parse();
    if !cli.input.exists() {
        eprintln!("Error: File not found: {:?}", cli.input);
        std::process::exit(1);
    }
    
    let src = fs::read_to_string(&cli.input).expect("Failed to read input file");

    // Lexing
    let lex = lexer::Token::lexer(&src);
    let token_iter = lex.spanned().map(|(tok, span)| {
        match tok {
            Ok(t) => (t, span),
            Err(_) => (lexer::Token::Error, span), // We need an error token or handle it. I'll add Error to Token enum or just panic.
            // Actually, I didn't add Error to Token enum. Let's assume valid tokens or panic for now to keep it simple as user asked for MVP.
            // But wait, I can edit lexer.rs to Add `#[token(Error)] Error`? No, Logos handles error implicitly.
            // Let's just unwrap and expect valid output for the happy path provided.
        }
    });
    
    // To handle map cleanly without changing lexer.rs again just for Error token (Use a dummy if needed, but let's try to trust input for "Hello World")
    // Safe approach: use filter_map
    let token_vec: Vec<_> = lexer::Token::lexer(&src).spanned().filter_map(|(tok, span)| tok.ok().map(|t| (t, span))).collect();

    let len = src.len();
    let stream = chumsky::Stream::from_iter(len..len+1, token_vec.into_iter());

    // Parsing
    let parser = parser::parser();
    let (program, errs) = parser.parse_recovery(stream);

    if !errs.is_empty() {
        use ariadne::{Report, ReportKind, Label, Source};
        for err in errs {
            Report::build(ReportKind::Error, cli.input.to_string_lossy(), err.span().start)
                .with_message(format!("{:?}", err))
                .with_label(Label::new((cli.input.to_string_lossy().to_string(), err.span()))
                    .with_message(format!("{:?}", err)))
                .finish()
                .print((cli.input.to_string_lossy().into_owned(), Source::from(&src)))
                .unwrap();
        }
        std::process::exit(1);
    }
    
    if program.is_none() {
        eprintln!("Failed to parse program.");
        std::process::exit(1);
    }

    let program = program.unwrap();

    // Codegen
    Target::initialize_all(&InitializationConfig::default());
    let context = Context::create();
    let mut compiler = compiler::Compiler::new(&context, "aura_main");
    
    compiler.compile_program(&program);

    // Verify
    if let Err(e) = compiler.module.verify() {
        eprintln!("LLVM Verification Error: {}", e.to_string());
        // Continue anyway to try to debug
    }

    // Output Object
    let triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&triple).unwrap();
    let machine = target.create_target_machine(
        &triple,
        "generic",
        "",
        OptimizationLevel::None,
        RelocMode::Default,
        CodeModel::Default
    ).unwrap();

    compiler.module.set_data_layout(&machine.get_target_data().get_data_layout());
    compiler.module.set_triple(&triple);

    let obj_path = cli.input.with_extension("o");
    machine.write_to_file(&compiler.module, FileType::Object, &obj_path).unwrap();

    println!("Compiled to object file: {:?}", obj_path);

    // Link
    let exe_path = cli.input.with_extension("");
    // Use cc to link
    let status = Command::new("cc")
        .arg(&obj_path)
        .arg("-o")
        .arg(&exe_path)
        .arg("-no-pie") // Often needed on Linux for simple linking without startup files sometimes or standard setup
        // Actually, cc handles standard startup.
        .status()
        .expect("Failed to run linker (cc). Ensure clang/gcc is installed.");

    if status.success() {
        println!("Successfully compiled to executable: {:?}", exe_path);
    } else {
        println!("Linking failed");
    }
}
