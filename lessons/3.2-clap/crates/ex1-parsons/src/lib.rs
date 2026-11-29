//! 3.2-ex1 · Parsons problem
//!
//! Put these lines inside `describe` in the right order.
//!
//! ```text
//!         Cmd::Info => "info".to_string(),
//!     Ok(line)
//!     let cli = Cli::try_parse_from(args)?;
//!     };
//!     let line = match cli.cmd {
//!         Cmd::Shift { by } => format!("shift by {by} ms"),
//! ```

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "subtool")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Move every cue.
    Shift {
        /// Milliseconds, may be negative.
        #[arg(long, allow_negative_numbers = true)]
        by: i64,
    },
    /// Show facts about the file.
    Info,
}

/// What the command line asks for, as one line of text.
pub fn describe(args: &[&str]) -> Result<String, clap::Error> {
    todo!("arrange the lines above: {args:?}")
}
