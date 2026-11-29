//! 4.5-ex2 · Fill the gap: fewer allocations
//!
//! This doesn't compile until you fill in the three `___`.

pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// All texts joined by " / ", with exactly one allocation.
pub fn join_texts(cues: &[Cue]) -> String {
    let len = cues.iter().map(|c| c.text.len()).sum::<usize>() + 3 * cues.len().saturating_sub(1);
    let mut out = String::___(len);
    for (i, c) in cues.iter().enumerate() {
        if i > 0 {
            out.push_str(" / ");
        }
        out.push_str(&c.text);
    }
    out
}

/// How many texts are longer than `max` characters. No allocation.
pub fn count_long(cues: &[Cue], max: usize) -> usize {
    cues.iter().filter(|c| c.text.___().count() > max).___()
}
