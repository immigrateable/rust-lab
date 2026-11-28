//! Prove 1.5 (variant f)
//!
//! Implement by hand, no crates:
//! - `Display`: Empty -> "empty rate", Zero -> "rate must not be 0",
//!   Bad(e) -> "bad rate: <e>"
//! - `std::error::Error`, where `source()` returns the ParseIntError for Bad
//! - `From<ParseIntError> for RateError`, so `?` works in `parse_rate`

use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum RateError {
    Empty,
    Zero,
    Bad(ParseIntError),
}

/// Frames per second from text (spaces allowed): "" is Empty, "0" is Zero, "x" is Bad.
pub fn parse_rate(s: &str) -> Result<u32, RateError> {
    todo!("{s}")
}
