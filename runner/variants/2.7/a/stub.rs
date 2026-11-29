//! Prove 2.7 (variant a)

#[derive(Debug, PartialEq)]
pub struct Config {
    /// Default "en".
    pub lang: String,
    /// Default 16.
    pub font_size: u32,
    /// Default 0.
    pub offset_ms: i64,
    /// Default ["srt"].
    pub formats: Vec<String>,
}

/// The config in `json`; missing fields take their defaults. Bad JSON or a wrong type is an Err.
pub fn load(json: &str) -> Result<Config, serde_json::Error> {
    todo!("{json}")
}
