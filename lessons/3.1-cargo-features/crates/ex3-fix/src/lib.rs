//! 3.1-ex3 · Fix the bug
//!
//! Two bugs: the default build fails, then the build with `--features json` fails.

pub struct Cue {
    pub ms: u64,
    pub text: String,
}

/// The cues as `[[ms,"text"],...]`. Only with the `json` feature.
#[cfg(feature = "jsn")]
pub fn to_json(cues: &[Cue]) -> String {
    let pairs: Vec<(u64, &str)> = cues.iter().map(|c| (c.ms, c.text.as_str())).collect();
    serde_json::to_string(&pairs).unwrap()
}

/// "N cues", plus the JSON on a second line when the `json` feature is on.
pub fn summary(cues: &[Cue]) -> String {
    let out = format!("{} cues", cues.len());
    format!("{out}\n{}", to_json(cues))
}
