//! 1.5-ex1 · Parsons problem
//!
//! Put these lines inside `parse_ms` in the right order and fill the blank (`___`).
//!
//! ```text
//!     Ok(s * 1000 + ms)
//!     let ms: u64 = ms_text.parse()___;
//!     let s: u64 = s_text.parse()?;
//!     let (s_text, ms_text) = stamp.split_once(',').unwrap_or((stamp, "0"));
//! ```

use std::num::ParseIntError;

/// "12,500" (seconds,milliseconds) → 12500. "7" → 7000. Bad numbers → Err.
pub fn parse_ms(stamp: &str) -> Result<u64, ParseIntError> {
    todo!("arrange the lines above for {stamp:?}")
}
