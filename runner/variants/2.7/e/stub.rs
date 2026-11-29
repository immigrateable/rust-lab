//! Prove 2.7 (variant e)

#[derive(Debug, PartialEq)]
pub struct Cue {
    /// "start": "00:00:01,000"
    pub start_ms: u64,
    /// "end": "00:00:02,500"
    pub end_ms: u64,
    pub text: String,
}

/// Converts between `u64` milliseconds and "HH:MM:SS,mmm". Write `serialize` and
/// `deserialize` here; a malformed string is a deserialize error.
pub mod srt_time {}

pub fn to_json(cues: &[Cue]) -> String {
    todo!("{cues:?}")
}

pub fn from_json(json: &str) -> Result<Vec<Cue>, serde_json::Error> {
    todo!("{json}")
}
