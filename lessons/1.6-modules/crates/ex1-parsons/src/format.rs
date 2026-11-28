//! Text formats for timestamps.

/// Milliseconds as an SRT time: `HH:MM:SS,mmm`.
pub fn srt_time(ms: u64) -> String {
    let (h, rest) = (ms / 3_600_000, ms % 3_600_000);
    let (m, rest) = (rest / 60_000, rest % 60_000);
    format!("{h:02}:{m:02}:{:02},{:03}", rest / 1000, rest % 1000)
}
