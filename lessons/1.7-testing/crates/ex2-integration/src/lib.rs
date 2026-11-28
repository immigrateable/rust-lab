//! 1.7-ex2 · Integration tests
//!
//! This code is correct. Write tests in `tests/timing.rs` that use only the public API.

/// Moves a time by `delta` ms, never below zero.
pub fn shift(ms: u64, delta: i64) -> u64 {
    ms.saturating_add_signed(delta)
}

/// True if `text` can be spoken in `slot_ms` at 15 characters per second.
pub fn fits_slot(text: &str, slot_ms: u64) -> bool {
    let chars = text.chars().count() as u64;
    chars * 1000 <= slot_ms * 15
}
