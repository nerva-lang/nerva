mod args;

use clap::Parser;
use std::fs;
use std::process::exit;

fn main() {
    let args = args::Args::parse();

    let _source = match fs::read_to_string(&args.input_file) {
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

    println!("Successfully read source file: {}", args.input_file.display());
    if let Some(output_file) = args.output_file {
        println!("Output file specified: {}", output_file.display());
    } else {
        println!("No output file specified.");
    }
}
