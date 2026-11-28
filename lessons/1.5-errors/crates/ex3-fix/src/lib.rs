//! 1.5-ex3 · Fix the bug: crashes on bad input
//!
//! Return errors instead of crashing. The tests expect
//! `parse_size(s: &str) -> Result<(u32, u32), SizeError>`.

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum SizeError {
    #[error("expected WIDTHxHEIGHT")]
    MissingX,
    #[error("bad number: {0}")]
    Number(#[from] ParseIntError),
}

/// "1920x1080" → (1920, 1080).
pub fn parse_size(s: &str) -> (u32, u32) {
    let (w, h) = s.split_once('x').unwrap();
    (w.parse().unwrap(), h.parse().unwrap())
}
