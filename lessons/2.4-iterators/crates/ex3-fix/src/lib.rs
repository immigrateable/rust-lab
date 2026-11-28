//! 2.4-ex3 · Fix the bug: two of them
//!
//! - `parse_starts` doesn't compile.
//! - `gaps` compiles, and its tests fail.

use std::num::ParseIntError;

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
}

/// One start time per line; blank lines are skipped. Any other bad line is an error.
pub fn parse_starts(text: &str) -> Result<Vec<u64>, ParseIntError> {
    let starts: Vec<u64> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse::<u64>())
        .collect();
    Ok(starts)
}

/// For each cue after the first: its start minus the previous cue's end (0 when they
/// overlap). Cues are sorted by start.
pub fn gaps(cues: &[Cue]) -> Vec<u64> {
    cues.iter()
        .zip(cues.iter())
        .map(|(prev, next)| next.start_ms.saturating_sub(prev.end_ms))
        .collect()
}
