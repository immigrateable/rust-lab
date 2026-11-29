//! 3.1-ex2 · Fill the gap: a feature with an optional dependency
//!
//! This doesn't compile until you fill in both `___`.

pub struct Cue {
    pub ms: u64,
    pub text: String,
}

/// One "ms text" line per cue. In every build.
pub fn to_text(cues: &[Cue]) -> String {
    todo!("{}", cues.len())
}

/// A JSON array of `{"ms":..,"text":..}`. Only with the `json` feature.
#[cfg(___)]
pub fn to_json(cues: &[Cue]) -> String {
    let items: Vec<serde_json::Value> = cues
        .iter()
        .map(|c| serde_json::json!({ "ms": c.ms, "text": c.text }))
        .collect();
    serde_json::Value::Array(items).to_string()
}

/// The features this build has: ["json"] or [].
pub fn features() -> Vec<&'static str> {
    if ___ { vec!["json"] } else { vec![] }
}
