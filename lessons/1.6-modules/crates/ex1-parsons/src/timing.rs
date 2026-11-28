//! Internal timing helpers.

/// Shifts a time by `delta` milliseconds, never below zero.
pub fn shift(ms: u64, delta: i64) -> u64 {
    ms.saturating_add_signed(delta)
}
