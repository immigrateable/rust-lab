//! 2.1-ex3 · Fix the bug: one Vec, two types
//!
//! The tests expect `default_filters() -> Vec<Box<dyn Filter>>` and
//! `apply(filters: &[Box<dyn Filter>], lines: &[&str]) -> Vec<&str>`.

/// Decides whether a subtitle line is shown.
pub trait Filter {
    fn keep(&self, line: &str) -> bool;
}

/// Keeps lines of at most this many characters.
pub struct MaxLen(pub usize);

impl Filter for MaxLen {
    fn keep(&self, line: &str) -> bool {
        line.chars().count() <= self.0
    }
}

/// Drops sound descriptions like "[music]".
pub struct NoBrackets;

impl Filter for NoBrackets {
    fn keep(&self, line: &str) -> bool {
        !line.starts_with('[')
    }
}

/// The filters the extension applies by default.
pub fn default_filters() -> Vec<impl Filter> {
    vec![MaxLen(42), NoBrackets]
}

/// The lines every filter keeps, in order.
pub fn apply<'a>(filters: &[impl Filter], lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|line| filters.iter().all(|f| f.keep(line)))
        .collect()
}
