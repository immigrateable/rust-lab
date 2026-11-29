//! 2.7-ex2 · Fill the gap: matching the JSON
//!
//! This doesn't compile until you fill in the three `___`.

use serde::{Deserialize, Serialize};

/// One line of the JSON array the player script reads.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(___)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    #[serde(___)]
    pub speaker: Option<String>,
    #[serde(___)]
    pub tags: Vec<String>,
}

pub fn to_json(cue: &Cue) -> String {
    todo!("{cue:?}")
}

pub fn from_json(json: &str) -> Result<Cue, serde_json::Error> {
    todo!("{json}")
}
