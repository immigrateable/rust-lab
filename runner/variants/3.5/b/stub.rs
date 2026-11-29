//! Prove 3.5 (variant b)

use std::time::Duration;
use tokio::time::sleep;

/// Pretend network: takes `name.len() * 10` ms, gives the uppercased name.
pub async fn fetch(name: &str) -> String {
    sleep(Duration::from_millis(name.len() as u64 * 10)).await;
    name.to_uppercase()
}

#[derive(Debug, PartialEq)]
pub struct TimedOut {
    pub after_ms: u64,
}

pub async fn with_limit(name: &str, limit_ms: u64) -> Result<String, TimedOut> {
    todo!("{name} {limit_ms}")
}
