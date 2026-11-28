//! Prove 2.4 (variant d)
//!
//! No `for`, `while`, `loop` or `Vec`: return an iterator, not a collection.

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
}

/// For each pair of neighbouring cues (sorted by start): the next start minus the
/// previous end, or 0 when they overlap. Fill in the return type.
pub fn gaps(cues: &[Cue]) -> ___ {
    todo!("{}", cues.len())
}

/// The longest gap; None with fewer than 2 cues.
pub fn longest_gap(cues: &[Cue]) -> Option<u64> {
    todo!("{}", cues.len())
}
