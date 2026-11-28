//! 1.4-ex1 · Parsons problem
//!
//! Put these lines inside `word_counts` in the right order and fill the blank (`___`).
//!
//! ```text
//!     let mut counts = HashMap::new();
//!         *counts.entry(word).___(0) += 1;
//!     counts
//!     for word in text.split_whitespace() {
//!     }
//! ```

use std::collections::HashMap;

/// How many times each whitespace-separated word appears. Words borrow from `text`.
pub fn word_counts(text: &str) -> HashMap<&str, usize> {
    todo!("arrange the lines above for {text:?}")
}
