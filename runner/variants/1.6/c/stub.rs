//! Prove 1.6 (variant c)
//!
//! Wanted: `use variant::prelude::*;` gives `Cue` and `shift_all`. `engine` is internal.

pub mod engine {
    #[derive(Debug, PartialEq)]
    pub struct Cue {
        pub start_ms: u64,
    }

    /// Shifts every cue by `delta` ms, never below 0.
    pub fn shift_all(cues: &mut [Cue], delta: i64) {
        for c in cues {
            c.start_ms = c.start_ms.saturating_add_signed(delta);
        }
    }
}
