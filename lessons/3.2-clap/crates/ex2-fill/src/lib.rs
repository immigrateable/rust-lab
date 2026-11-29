//! 3.2-ex2 · Fill the gap: describe the arguments
//!
//! This doesn't compile until you fill in the three `___`.

use clap::{Parser, ValueEnum};

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum Format {
    Srt,
    Vtt,
}

/// Convert a subtitle file.
#[derive(Parser, Debug)]
#[command(name = "convert", version)]
pub struct Args {
    /// The file to read.
    pub input: String,
    /// The format to write: srt or vtt. Default vtt.
    #[arg(short, long, ___)]
    pub to: Format,
    /// Where to write; standard output when missing.
    #[arg(short, long)]
    pub output: ___,
    /// Print what happens.
    #[arg(short, ___)]
    pub verbose: bool,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    Args::try_parse_from(args)
}
