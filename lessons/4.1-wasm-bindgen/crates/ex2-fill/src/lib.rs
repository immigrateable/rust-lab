//! 4.1-ex2 · Fill the gap: exports
//!
//! This doesn't compile until you fill in the three `___`.

use wasm_bindgen::___;

/// Lines look like "1000|Hello". The number of lines with a "|".
#[wasm_bindgen(js_name = ___)]
pub fn cue_count(text: &str) -> usize {
    text.lines().filter(|l| l.contains('|')).count()
}

/// The start times, in order. Lines whose time isn't a number are skipped.
#[___]
pub fn starts(text: &str) -> Vec<u32> {
    text.lines()
        .filter_map(|l| l.split_once('|'))
        .filter_map(|(ms, _)| ms.trim().parse().ok())
        .collect()
}
