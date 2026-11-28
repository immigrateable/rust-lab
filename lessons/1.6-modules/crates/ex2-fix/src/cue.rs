//! A subtitle cue.

pub struct Cue {
    start_ms: u64,
    text: String,
}

impl Cue {
    fn new(start_ms: u64, text: &str) -> Cue {
        Cue {
            start_ms,
            text: text.trim().to_string(),
        }
    }

    pub fn start_ms(&self) -> u64 {
        self.start_ms
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}
