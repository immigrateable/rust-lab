//! 3.2-ex3 · Fix the bug
//!
//! Two bugs, both at run time: the tests panic, then negative offsets are rejected.

use clap::Parser;

/// Shift a subtitle file.
#[derive(Parser, Debug)]
#[command(name = "shift")]
pub struct Args {
    /// Milliseconds to shift by, may be negative.
    #[arg(short, long)]
    pub offset: i64,
    /// Where to write; standard output when missing.
    #[arg(short, long)]
    pub output: Option<String>,
    /// The file to read.
    pub input: String,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    Args::try_parse_from(args)
}
