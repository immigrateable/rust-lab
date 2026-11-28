//! 1.5-ex2 · Fill the gap

use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum CueError {
    #[error("line {line}: missing \"-->\"")]
    MissingArrow { line: usize },
    #[error("line {line}: bad time {text:?}")]
    BadTime { line: usize, text: String },
}

/// Parses "start --> end" (both milliseconds) found on line number `line`.
pub fn parse_timing(text: &str, line: usize) -> Result<(u64, u64), CueError> {
    let (a, b) = text
        .split_once("-->")
        .ok_or(todo!("the MissingArrow error for this line"))?;
    let start = a.trim().parse().map_err(|_| CueError::BadTime {
        line,
        text: a.trim().to_string(),
    })?;
    let end: u64 = todo!("parse {b:?} the same way as the start");
    Ok((start, end))
}
