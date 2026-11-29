//! 5.1-ex4 · Mixed: commands with your own error type

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("line {0}: bad cue")]
    BadCue(usize),
    #[error("no cues")]
    Empty,
}

// Write `impl Serialize for Error` (as its message), a `Cue` type, and the commands:
// - parse_cues(text): lines "start|end|text" in ms; blank lines skipped; a line that doesn't
//   parse is Error::BadCue(line number from 1); no cues at all is Error::Empty.
// - total_ms(cues): the sum of end - start.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
