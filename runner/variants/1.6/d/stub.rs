//! Prove 1.6 (variant d)
//!
//! Wanted public API: `variant::Cue` and `variant::render`. `formats` must be private.

pub mod formats {
    pub mod model {
        #[derive(Debug, PartialEq)]
        pub struct Cue {
            pub start_ms: u32,
            pub text: String,
        }
    }

    pub mod srt {
        use super::model::Cue;

        /// One "start_ms text" line per cue.
        pub fn render(cues: &[Cue]) -> String {
            cues.iter()
                .map(|c| format!("{} {}\n", c.start_ms, c.text))
                .collect()
        }
    }
}
