//! 3.5-ex1 · Parsons problem
//!
//! Put these lines inside `total` in the right order.
//!
//! ```text
//!     while let Some(res) = set.join_next().await {
//!     sum
//!         set.spawn(async move { fetch_len(&name, 100).await });
//!     let mut set = JoinSet::new();
//!     }
//!         sum += res.unwrap();
//!     for name in names {
//!     let mut sum = 0;
//!     }
//! ```

use tokio::task::JoinSet;

use std::time::Duration;
use tokio::time::sleep;

/// Pretends to fetch `name` over the network: waits `ms`, then gives its length.
pub async fn fetch_len(name: &str, ms: u64) -> usize {
    sleep(Duration::from_millis(ms)).await;
    name.len()
}

/// The total length of all names, fetched at the same time.
pub async fn total(names: Vec<String>) -> usize {
    let _ = JoinSet::<usize>::new;
    todo!("arrange the lines above: {names:?}")
}
