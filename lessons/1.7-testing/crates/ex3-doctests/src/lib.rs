//! 1.7-ex3 · Doc tests
//!
//! This code is correct. Add examples to the doc comments below. Each example is a
//! code block in `///` lines; `cargo test` runs it.

/// Milliseconds as an SRT timestamp `HH:MM:SS,mmm`.
pub fn srt_time(ms: u64) -> String {
    let (h, rest) = (ms / 3_600_000, ms % 3_600_000);
    let (m, rest) = (rest / 60_000, rest % 60_000);
    format!("{h:02}:{m:02}:{:02},{:03}", rest / 1000, rest % 1000)
}

/// Whole seconds from text; `None` for anything that isn't a non-negative integer.
pub fn parse_seconds(s: &str) -> Option<u64> {
    s.trim().parse().ok()
}
