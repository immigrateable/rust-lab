//! Prove 1.7 (variant c). The code is correct: write the tests.

/// Can a viewer read `text` in `ms`? Limit: 17 characters per second.
pub fn reading_ok(text: &str, ms: u64) -> bool {
    let chars = text.chars().count() as u64;
    chars * 1000 <= ms * 17
}
