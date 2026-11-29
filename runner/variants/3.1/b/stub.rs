//! Prove 3.1 (variant b)

pub struct Cue {
    pub ms: u64,
    pub text: String,
}

/// "ms|text" lines, each ending in "\n". In every build.
pub fn to_lines(cues: &[Cue]) -> String {
    todo!("{}", cues.len())
}

// Only with the `json` feature: `pub fn to_json(cues: &[Cue]) -> String`, a JSON array of
// objects {"ms":..,"text":..} built with serde_json.
