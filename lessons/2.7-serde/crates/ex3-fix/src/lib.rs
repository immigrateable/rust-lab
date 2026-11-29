//! 2.7-ex3 · Fix the bug
//!
//! Two bugs: first a compile error, then the tests fail on real data.

use serde::Deserialize;

#[derive(Debug, PartialEq)]
pub enum Kind {
    Dialogue,
    Song,
}

#[derive(Debug)]
pub struct Cue {
    pub text: String,
    pub kind: Kind,
}

#[derive(Debug, Deserialize)]
pub struct Track {
    pub lang: String,
    pub cues: Vec<Cue>,
}

/// The track in `json`.
pub fn load(json: &str) -> Result<Track, serde_json::Error> {
    serde_json::from_str(json)
}

/// How many cues of this kind.
pub fn count(track: &Track, kind: Kind) -> usize {
    track.cues.iter().filter(|c| c.kind == kind).count()
}
