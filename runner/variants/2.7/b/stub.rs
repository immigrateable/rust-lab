//! Prove 2.7 (variant b)

#[derive(Debug, PartialEq)]
pub enum Event {
    /// `{"type":"cue","text":"Hi","ms":1000}`
    Cue { text: String, ms: u64 },
    /// `{"type":"pause","ms":500}`
    Pause { ms: u64 },
    /// `{"type":"chapter","title":"Intro"}`
    Chapter { title: String },
}

/// The events in a JSON array.
pub fn parse(json: &str) -> Result<Vec<Event>, serde_json::Error> {
    todo!("{json}")
}

/// Sum of the `ms` of cues and pauses.
pub fn total_ms(events: &[Event]) -> u64 {
    todo!("{events:?}")
}

/// Cue texts, in order.
pub fn texts(events: &[Event]) -> Vec<&str> {
    todo!("{events:?}")
}
