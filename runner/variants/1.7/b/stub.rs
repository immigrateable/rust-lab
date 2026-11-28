//! Prove 1.7 (variant b). The code is correct: write the tests.

/// Index of the first cue starting at or after `now_ms` (cues sorted by start).
pub fn next_cue(starts_ms: &[u64], now_ms: u64) -> Option<usize> {
    starts_ms.iter().position(|&s| s >= now_ms)
}
