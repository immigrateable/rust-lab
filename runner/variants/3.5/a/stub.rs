//! Prove 3.5 (variant a)

use std::time::Duration;
use tokio::time::sleep;

/// Pretend network: takes `name.len() * 10` ms, gives the uppercased name.
pub async fn fetch(name: &str) -> String {
    sleep(Duration::from_millis(name.len() as u64 * 10)).await;
    name.to_uppercase()
}

/// `fetch` for every name, all at once; results in input order.
pub async fn fetch_all(names: Vec<String>) -> Vec<String> {
    todo!("{names:?}")
}
