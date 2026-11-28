//! 2.4-ex4 · Mixed (iterators + 1.4 collections)
//!
//! No `for`, `while` or `loop` in this file: adapters only.
//!
//! - `words`: the words of `text`, lowercased, with non-alphanumeric characters
//!   trimmed from both ends; words that end up empty are skipped.
//! - `top_words`: the `n` most used words across all cues with their counts, most
//!   used first; equal counts in alphabetical order.
//! - `vocabulary`: how many different words the cues use.

use std::collections::{HashMap, HashSet};

pub struct Cue {
    pub text: String,
}

pub fn words(text: &str) -> impl Iterator<Item = String> {
    todo!("{text}");
    std::iter::empty()
}

pub fn top_words(cues: &[Cue], n: usize) -> Vec<(String, usize)> {
    let _counts: HashMap<String, usize> = HashMap::new();
    todo!("{} cues, top {n}", cues.len())
}

pub fn vocabulary(cues: &[Cue]) -> usize {
    let _seen: HashSet<String> = HashSet::new();
    todo!("{}", cues.len())
}
