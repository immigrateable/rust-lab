//! Prove 1.7 (variant d). The code is correct: write the tests.

/// Reading speed of a subtitle: characters per second, rounded down. 0 when `ms` is 0.
pub fn chars_per_second(chars: u32, ms: u32) -> u32 {
    (chars * 1000).checked_div(ms).unwrap_or(0)
}
