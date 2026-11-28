//! Prove 1.7 (variant a). The code is correct: write the tests.

/// Volume while dubbing: a third of `base` while someone speaks, otherwise `base`.
pub fn ducked(base: u8, speaking: bool) -> u8 {
    if speaking { base / 3 } else { base }
}
