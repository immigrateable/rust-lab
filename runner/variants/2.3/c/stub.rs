//! Prove 2.3 (variant c)
//!
//! Sort in place with `sort_by` / `sort_by_key` and closures. Don't implement Ord.
//! - `by_speaker`: speaker A to Z, then start time.
//! - `longest_first`: most characters first; equal lengths keep their order.

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub speaker: String,
    pub text: String,
}

pub fn by_speaker(cues: &mut [Cue]) {
    todo!("{}", cues.len())
}

pub fn longest_first(cues: &mut [Cue]) {
    todo!("{}", cues.len())
}
