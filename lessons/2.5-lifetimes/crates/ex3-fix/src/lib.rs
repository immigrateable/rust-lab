//! 2.5-ex3 · Fix the bug: two of them
//!
//! - `first_speaker` doesn't compile (E0106).
//! - Fix it and `summary` doesn't compile either (E0515).

pub struct Cue {
    pub speaker: String,
    pub text: String,
}

/// The speaker of the first cue, or `fallback` when there are no cues.
pub fn first_speaker(cues: &[Cue], fallback: &str) -> &str {
    cues.first().map_or(fallback, |c| c.speaker.as_str())
}

pub struct Summary<'a> {
    pub title: &'a str,
    pub cues: usize,
}

/// "N cues by SPEAKER", with "nobody" when there are no cues.
pub fn summary(cues: &[Cue]) -> Summary {
    let title = format!("{} cues by {}", cues.len(), first_speaker(cues, "nobody"));
    Summary {
        title: &title,
        cues: cues.len(),
    }
}
