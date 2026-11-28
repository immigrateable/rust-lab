//! Prove 1.5 (variant b)

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum DurationError {
    #[error("line {line}: {source}")]
    Bad { line: usize, source: ParseIntError },
}

/// Sum of the durations (whole milliseconds, one per line, spaces allowed).
/// The first unparsable line gives `Bad` with its 1-based line number.
pub fn total_ms(lines: &[&str]) -> Result<u64, DurationError> {
    todo!("{}", lines.len())
}
