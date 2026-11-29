//! Prove 4.7 (variant c)

use serde_json::{Map, Value};

/// Items to store: "cues_0".."cues_{k-1}" with pieces of at most `max` bytes (max >= 4),
/// and "cues_n" with k.
pub fn chunk(text: &str, max: usize) -> Map<String, Value> {
    todo!("{text} {max}")
}

/// The text again, or None when "cues_n" or a piece is missing.
pub fn unchunk(items: &Map<String, Value>) -> Option<String> {
    todo!("{}", items.len())
}
