//! Prove 1.6 (variant e). This doesn't compile: fix the paths.
//!
//! Wanted public API: `variant::Clip`, `variant::player::end_of`,
//! `variant::player::controls::skip`. `model` must stay private.

mod model {
    #[derive(Debug, PartialEq)]
    pub struct Clip {
        pub at_ms: u32,
        pub len_ms: u32,
    }
}

pub use model::Clip;

pub mod player {
    /// Where the clip ends.
    pub fn end_of(clip: &Clip) -> u32 {
        clip.at_ms + clip.len_ms
    }

    pub mod controls {
        use model::Clip;

        /// Skipping a clip jumps to its end, plus a 250 ms gap.
        pub fn skip(clip: &Clip) -> u32 {
            end_of(clip) + 250
        }
    }
}
