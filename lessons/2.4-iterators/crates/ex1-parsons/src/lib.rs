//! 2.4-ex1 · Parsons problem
//!
//! Put these lines inside `speaker_lines` in the right order.
//!
//! ```text
//!         .collect()
//!         .filter(|t| !t.is_empty())
//!     cues.iter()
//!         .map(|c| c.text.trim().to_string())
//!         .filter(|c| c.speaker == who)
//! ```

pub struct Cue {
    pub speaker: String,
    pub text: String,
}

/// The trimmed texts of `who`'s cues, in order, without empty ones.
pub fn speaker_lines(cues: &[Cue], who: &str) -> Vec<String> {
    todo!("arrange the lines above for {} cues of {who}", cues.len())
}
