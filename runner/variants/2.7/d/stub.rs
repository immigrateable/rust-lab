//! Prove 2.7 (variant d)

#[derive(Debug, PartialEq)]
pub struct Cue {
    /// JSON key "s".
    pub start_ms: u64,
    /// JSON key "e".
    pub end_ms: u64,
    /// JSON key "t".
    pub text: String,
    /// Left out of the JSON when it's "en"; "en" when missing.
    pub lang: String,
    /// Never in the JSON; 0 after reading.
    pub cached_width: u32,
}

pub fn to_json(cue: &Cue) -> String {
    todo!("{cue:?}")
}

pub fn from_json(json: &str) -> Result<Cue, serde_json::Error> {
    todo!("{json}")
}
