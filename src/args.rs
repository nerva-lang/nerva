use clap::{Parser, ValueHint};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "nerva", author, version, about = "The Nerva Programming Language Compiler", long_about = None)]
pub struct Args {
    /// The path to the input file
    #[arg(value_hint = ValueHint::FilePath)]
    pub input_file: PathBuf,

    /// The path to the output file
    #[arg(short, long, value_hint = ValueHint::FilePath)]
    pub output_file: Option<PathBuf>,
}
