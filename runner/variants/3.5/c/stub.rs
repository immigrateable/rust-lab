//! Prove 3.5 (variant c)

use std::time::Duration;
use tokio::time::sleep;

/// A mirror answers with its name after `delay_ms`.
pub async fn ask(name: String, delay_ms: u64) -> String {
    sleep(Duration::from_millis(delay_ms)).await;
    name
}

/// The first mirror to answer, or None when there are none.
pub async fn fastest(mirrors: Vec<(String, u64)>) -> Option<String> {
    todo!("{mirrors:?}")
}
