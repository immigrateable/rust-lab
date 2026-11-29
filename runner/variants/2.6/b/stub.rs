//! Prove 2.6 (variant b)

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// `HH:MM:SS,mmm`.
pub fn srt_time(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1_000 % 60,
        ms % 1_000
    )
}

pub trait Format {
    fn name(&self) -> &str;
    fn render(&self, cues: &[Cue]) -> String;
}

/// "srt": each cue as `n\nSTART --> END\ntext\n`, separated by a blank line, numbered from 1.
pub struct Srt;

/// "plain": the texts, one per line, each ending in `\n`.
pub struct Plain;

// Write `impl Format for Srt` and `impl Format for Plain`.

/// The format called `name`, or None.
pub fn format_for(name: &str) -> Option<Box<dyn Format>> {
    todo!("{name}")
}

/// Every format: srt, then plain.
pub fn all() -> Vec<Box<dyn Format>> {
    todo!()
}
