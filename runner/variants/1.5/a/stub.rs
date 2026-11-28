//! Prove 1.5 (variant a)

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum VolumeError {
    #[error("not a number: {0}")]
    NotANumber(#[from] ParseIntError),
    #[error("volume {0} is above 100")]
    TooLoud(u32),
}

/// Parses a volume 0..=100 from text (surrounding spaces allowed).
pub fn parse_volume(s: &str) -> Result<u8, VolumeError> {
    todo!("{s}")
}
