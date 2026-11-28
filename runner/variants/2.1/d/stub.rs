//! Prove 2.1 (variant d)
//!
//! Implement `std::str::FromStr` for `Speed` with `type Err = SpeedError;`:
//! - "1.5x" -> Speed(150), " 0.75x " -> Speed(75) (rounded to whole percent)
//! - no trailing 'x' -> NoX; the number doesn't parse -> Bad; outside 0.5..=2.0 -> OutOfRange

use std::num::ParseFloatError;

#[derive(Debug, PartialEq)]
pub enum SpeedError {
    NoX,
    Bad(ParseFloatError),
    OutOfRange,
}

/// Playback speed in percent: 50..=200.
#[derive(Debug, PartialEq)]
pub struct Speed(pub u16);
