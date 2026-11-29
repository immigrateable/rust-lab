//! 3.4-ex4 · Mixed: count words in parallel

use std::collections::HashMap;

/// How often each word appears across `texts`: words are split on whitespace and lowercased.
/// Uses up to `threads` threads (0 counts as 1).
pub fn word_counts(texts: &[&str], threads: usize) -> HashMap<String, usize> {
    todo!("{} {threads}", texts.len())
}
