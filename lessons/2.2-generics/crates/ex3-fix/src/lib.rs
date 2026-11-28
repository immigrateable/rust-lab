//! 2.2-ex3 · Fix the bug: missing bounds
//!
//! Add bounds only. Don't change the bodies.

use std::collections::HashSet;

/// Items joined with `sep`: join_all(&[1, 2], "-") is "1-2".
pub fn join_all<T>(items: &[T], sep: &str) -> String {
    items
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(sep)
}

/// How many different items there are.
pub fn count_distinct<T>(items: &[T]) -> usize {
    items.iter().collect::<HashSet<_>>().len()
}
