//! 2.7-ex4 · Mixed: load and check a track

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Track {
    pub lang: String,
    pub cues: Vec<Cue>,
}

#[derive(Debug, Error)]
pub enum LoadError {
    // Json: wraps serde_json::Error, message "bad JSON: <serde's message>"
    // Empty: message "no cues"
    // BadTiming { index }: message "cue {index}: end is not after start"
    // Overlap { index }: message "cue {index} starts before the previous one ends"
}

/// The track in `json`, checked: at least one cue, every cue ends after it starts, and no
/// cue starts before the previous one ends.
pub fn load_track(json: &str) -> Result<Track, LoadError> {
    todo!("{json}")
}

/// The track as pretty-printed JSON.
pub fn save_track(track: &Track) -> String {
    todo!("{track:?}")
}
