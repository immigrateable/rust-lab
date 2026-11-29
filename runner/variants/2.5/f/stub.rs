//! Prove 2.5 (variant f)
//!
//! No `clone`, `to_owned` or `format!`.

pub struct Cue {
    pub text: String,
}

/// Searches for a query it borrows.
pub struct Matcher<'q> {
    query: &'q str,
}

impl<'q> Matcher<'q> {
    pub fn new(query: &'q str) -> Self {
        Matcher { query }
    }

    /// The cues whose text contains the query, ignoring case, in order.
    pub fn find(&self, cues: &[Cue]) -> Vec<&Cue> {
        todo!("{} {}", self.query, cues.len())
    }

    /// `text` cut around the first exact match: (before, match, after). None without one.
    pub fn highlight(&self, text: &str) -> Option<(&str, &str, &str)> {
        todo!("{text}")
    }
}
