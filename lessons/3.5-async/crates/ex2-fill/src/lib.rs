//! 3.5-ex2 · Fill the gap: time limits and races
//!
//! This doesn't compile until you fill in the three `___`.

use std::time::Duration;
use tokio::time::{sleep, timeout};

/// Waits `ms`, then gives back the text.
pub async fn slow(text: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    text.to_string()
}

/// The text if it arrives within `limit_ms`, otherwise None.
pub async fn within(text: &str, ms: u64, limit_ms: u64) -> Option<String> {
    ___(Duration::from_millis(limit_ms), slow(text, ms)).await.___()
}

/// Whichever text arrives first.
pub async fn first(a: (&str, u64), b: (&str, u64)) -> String {
    tokio::___! {
        x = slow(a.0, a.1) => x,
        y = slow(b.0, b.1) => y,
    }
}
