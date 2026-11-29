//! Prove 2.5 (variant a)
//!
//! No `clone`, `to_owned`, `to_string`, `String::` or `format!`: return borrows.

pub struct Cue {
    pub speaker: String,
    pub text: String,
}

/// The text of `who`'s first cue, or `fallback` when `who` has none.
pub fn text_or(cues: &[Cue], who: &str, fallback: &str) -> &str {
    todo!("{} {who} {fallback}", cues.len())
}

/// The speaker of the first cue whose text contains `word`.
pub fn who_said(cues: &[Cue], word: &str) -> Option<&str> {
    todo!("{} {word}", cues.len())
}
