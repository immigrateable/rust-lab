//! 2.2-ex4 · Mixed (generics + 2.1 traits)
//!
//! - `impl Scored for Cue`: characters per second of `text` over `end_ms - start_ms`,
//!   rounded down; 0 when the cue has no duration.
//! - `impl Scored for Take`: its `rating`.
//! - `best`: the item with the highest score (the first one wins ties), None when empty.

pub trait Scored {
    fn score(&self) -> u32;
}

pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// One recorded take of a dubbed line.
pub struct Take {
    pub actor: String,
    pub rating: u32,
}

pub fn best<T: Scored>(items: &[T]) -> Option<&T> {
    todo!("{}", items.len())
}
