//! 4.5-ex3 · Fix the bug
//!
//! Right answers, wrong cost: both functions allocate on every call.

pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// True for "song" in any case.
pub fn is_song(kind: &str) -> bool {
    kind.to_lowercase() == "song"
}

/// How many cues are showing at `ms`.
pub fn active_count(cues: &[Cue], ms: u32) -> usize {
    cues.iter()
        .filter(|c| c.start_ms <= ms && ms < c.end_ms)
        .collect::<Vec<_>>()
        .len()
}
