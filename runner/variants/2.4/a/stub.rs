//! Prove 2.4 (variant a)
//!
//! No `for`, `while` or `loop`: adapters only.

pub struct Cue {
    pub text: String,
}

/// Non-blank texts, trimmed, one per line as "1. text", numbered from 1 over the kept
/// lines only, joined with "\n". No cues or only blank ones give "".
pub fn numbered(cues: &[Cue]) -> String {
    todo!("{}", cues.len())
}

/// Words (split on whitespace) across all cues.
pub fn word_count(cues: &[Cue]) -> usize {
    todo!("{}", cues.len())
}
