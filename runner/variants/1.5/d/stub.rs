//! Prove 1.5 (variant d)

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum StampError {
    #[error("missing ':' in {0:?}")]
    NoColon(String),
    #[error("bad number: {0}")]
    Number(#[from] ParseIntError),
    #[error("seconds {0} must be below 60")]
    Seconds(u32),
}

/// "mm:ss" (spaces around allowed) -> total seconds.
pub fn parse_stamp(s: &str) -> Result<u32, StampError> {
    todo!("{s}")
}
