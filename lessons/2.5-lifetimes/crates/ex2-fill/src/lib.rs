//! 2.5-ex2 · Fill the gap: a struct that borrows
//!
//! This doesn't compile until you fill in both `___`.

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// A read-only view of cues owned by someone else.
pub struct Track<'a> {
    cues: ___,
}

impl<'a> Track<'a> {
    pub fn new(cues: &'a [Cue]) -> Self {
        Track { cues }
    }

    /// The cue showing at `ms` (`start_ms <= ms < end_ms`). It borrows the cues, not the
    /// Track, so it can outlive the Track.
    pub fn at(&self, ms: u64) -> Option<___> {
        todo!("{ms}")
    }

    /// The texts that contain `word`, in order. They borrow the cues, not `word`.
    pub fn matching(&self, word: &str) -> Vec<&'a str> {
        todo!("{word}")
    }
}
