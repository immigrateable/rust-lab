//! Prove 1.4 (variant c)

use std::collections::BTreeMap;

/// Counts cue start times (in seconds) per minute: 0..=59 is minute 0, 60..=119 minute 1.
/// Minutes come out in ascending order; minutes with no cues are absent.
pub fn per_minute(stamps_s: &[u32]) -> BTreeMap<u32, usize> {
    todo!("{}", stamps_s.len())
}
