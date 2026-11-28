//! 1.4-ex2 · Fix the bug: too slow
//!
//! Correct, but quadratic. The big test has a time budget.

/// Items with duplicates removed, first occurrence kept, original order kept.
pub fn dedupe(items: &[String]) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for item in items {
        if !out.contains(&item.as_str()) {
            out.push(item);
        }
    }
    out
}
