//! 3.7-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then the wrong log level.

use tracing::{debug, instrument, warn};

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
}

pub struct Track {
    pub lang: String,
    pub cues: Vec<Cue>,
}

/// How many cues are usable (end after start). Each broken one is skipped with a warning.
#[instrument]
pub fn import(track: &Track) -> usize {
    let mut ok = 0;
    for (index, c) in track.cues.iter().enumerate() {
        if c.end_ms <= c.start_ms {
            debug!(index, "skipping cue with end before start");
            continue;
        }
        ok += 1;
    }
    ok
}
