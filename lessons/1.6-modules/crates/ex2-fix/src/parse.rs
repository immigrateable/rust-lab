//! Parsing cues from text.

use crate::cue::Cue;

/// "1500 Hola" → a cue at 1500 ms saying "Hola". `None` if the time isn't a number.
pub fn parse_line(line: &str) -> Option<Cue> {
    let (ms, text) = line.split_once(' ')?;
    Some(Cue::new(ms.parse().ok()?, text))
}
