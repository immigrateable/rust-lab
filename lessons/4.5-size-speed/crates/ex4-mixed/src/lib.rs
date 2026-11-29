//! 4.5-ex4 · Mixed: a fast cue index

pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// Cues sorted by start, ready for fast lookups.
pub struct Index {
    // your fields
}

impl Index {
    /// Err("not sorted") unless the cues are sorted by start_ms.
    pub fn build(cues: Vec<Cue>) -> Result<Index, &'static str> {
        todo!("{}", cues.len())
    }

    /// The text of the last cue starting at or before `ms`, if `ms` is before its end.
    /// O(log n), no allocation.
    pub fn text_at(&self, ms: u32) -> Option<&str> {
        todo!("{ms}")
    }
}
