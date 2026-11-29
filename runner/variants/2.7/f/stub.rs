//! Prove 2.7 (variant f)

use serde::Deserialize;

#[derive(Debug, PartialEq, Deserialize)]
pub struct Cue {
    pub ms: u64,
    pub text: String,
}

/// What went wrong on one line.
#[derive(Debug)]
pub struct LineError {
    /// 1-based line number.
    pub line: usize,
    pub error: serde_json::Error,
}

/// The good cues in order, and an error for every bad non-blank line, in order.
pub fn parse_lines(input: &str) -> (Vec<Cue>, Vec<LineError>) {
    todo!("{input}")
}
