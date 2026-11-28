//! Prove 1.7 (variant e). The code is correct: write the tests.

/// How many milliseconds two cues `[a_start, a_end)` and `[b_start, b_end)` overlap. 0 if they do not.
pub fn overlap_ms(a_start: u32, a_end: u32, b_start: u32, b_end: u32) -> u32 {
    let start = a_start.max(b_start);
    let end = a_end.min(b_end);
    end.saturating_sub(start)
}
