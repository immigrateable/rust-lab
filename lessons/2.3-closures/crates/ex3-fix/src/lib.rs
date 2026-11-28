//! 2.3-ex3 · Fix the bug: the closure bound
//!
//! Change `each_cue` only. Don't touch `total_chars` or `speakers`.

pub struct Cue {
    pub start_ms: u64,
    pub speaker: String,
    pub text: String,
}

/// Calls `f` on every cue, in start order.
pub fn each_cue<F: Fn(&Cue)>(cues: &[Cue], f: F) {
    let mut sorted: Vec<&Cue> = cues.iter().collect();
    sorted.sort_by_key(|c| c.start_ms);
    for c in sorted {
        f(c);
    }
}

/// Characters across all cues.
pub fn total_chars(cues: &[Cue]) -> usize {
    let mut n = 0;
    each_cue(cues, |c| n += c.text.chars().count());
    n
}

/// Speakers in order of first appearance, each once.
pub fn speakers(cues: &[Cue]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    each_cue(cues, |c| {
        if !seen.contains(&c.speaker) {
            seen.push(c.speaker.clone());
        }
    });
    seen
}
