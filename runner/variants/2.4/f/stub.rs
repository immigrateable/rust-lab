//! Prove 2.4 (variant f)
//!
//! No `for`, `while`, `loop` or `let mut`: one chain per function.

/// Durations played back to back from 0: the end time of each.
/// `running_end(&[500, 1000, 250])` is `[500, 1500, 1750]`.
pub fn running_end(durations: &[u64]) -> Vec<u64> {
    todo!("{}", durations.len())
}

/// How many durations, played from the first, end at or before `limit_ms`.
pub fn fits(durations: &[u64], limit_ms: u64) -> usize {
    todo!("{} {limit_ms}", durations.len())
}
