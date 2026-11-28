//! 2.3-ex4 · Mixed (closures + 2.2 bounds)
//!
//! - `group_by`: add the bounds it needs and write the body. Items keep their order
//!   inside each group.
//! - `by_second`: cues grouped by the whole second they start in (1500 ms is second 1).
//! - `by_speaker`: cues grouped by speaker.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub speaker: String,
    pub text: String,
}

pub fn group_by<T, K, F>(items: Vec<T>, key: F) -> BTreeMap<K, Vec<T>> {
    todo!("group {} items", items.len())
}

pub fn by_second(cues: Vec<Cue>) -> BTreeMap<u64, Vec<Cue>> {
    todo!("{}", cues.len())
}

pub fn by_speaker(cues: Vec<Cue>) -> BTreeMap<String, Vec<Cue>> {
    todo!("{}", cues.len())
}
