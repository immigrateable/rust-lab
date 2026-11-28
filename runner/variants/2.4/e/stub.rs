//! Prove 2.4 (variant e)
//!
//! No sorting: walk both tracks once.

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub text: String,
}

/// Every cue of `a` and `b`, sorted by start. Both inputs are already sorted. On equal
/// starts, the cue from `a` comes first.
pub fn merge(a: Vec<Cue>, b: Vec<Cue>) -> Vec<Cue> {
    todo!("{} + {}", a.len(), b.len())
}
