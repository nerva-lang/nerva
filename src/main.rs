mod args;
pub mod lexer;
pub mod span;
pub mod token;
pub mod diagnostic;

use clap::Parser;
use std::fs;
use std::process::exit;
use crate::diagnostic::Diagnostics;
use crate::lexer::Lexer;

fn main() {
    let args = args::Args::parse();

    let source = match fs::read_to_string(&args.input_file) {
        Ok(content) => content,
        Err(err) => {
            eprintln!(
                "error: failed to read source file {}: {}",
                args.input_file.display(),
                err
            );
            exit(1);
        }
    };

    let mut diags = Diagnostics::new();
    let mut lxr = Lexer::new(&source, &mut diags);

    let tokens = lxr.tokenize();

    if diags.has_errors() {
        diags.print(&source);
        exit(1);
    }

    for token in tokens {
        println!("{:?}", token.kind);
    }

    diags.print(&source);
}
