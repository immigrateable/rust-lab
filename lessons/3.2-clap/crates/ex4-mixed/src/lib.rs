//! 3.2-ex4 · Mixed: a whole CLI, testable
//!
//! The input has one cue per line: `<ms> <text>`, e.g. `1500 Hello there`. Blank lines are
//! skipped. Commands (program name `cues`):
//!
//! - `cues count`: prints the number of cues and a newline. Help text: "Count the cues".
//! - `cues shift --by <ms>`: prints every cue moved by `<ms>` (may be negative), same format.
//!
//! Exit codes and output:
//!
//! - 0 and the result on success; 0 and clap's text for `--help` and `--version`.
//! - 1 and `line N: bad time` when a line doesn't start with a number (N counts every line
//!   from 1, blank ones too), or `line N: would be negative` when a shift goes below 0.
//! - 2 and clap's message for bad arguments.

pub fn run(args: &[&str], input: &str) -> (i32, String) {
    todo!("{args:?} {input}")
}
