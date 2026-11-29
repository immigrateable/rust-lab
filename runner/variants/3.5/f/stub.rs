//! Prove 3.5 (variant f)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Records how many jobs run at once.
#[derive(Default)]
pub struct Gauge {
    now: AtomicUsize,
    pub max: AtomicUsize,
}

impl Gauge {
    /// One job: counts itself as running for `ms`.
    pub async fn work(&self, ms: u64) {
        let n = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.max.fetch_max(n, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(ms)).await;
        self.now.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Calls `gauge.work(ms)` for every job, concurrently, at most `limit` (at least 1) at once.
pub async fn run_limited(gauge: std::sync::Arc<Gauge>, jobs: Vec<u64>, limit: usize) {
    let _ = gauge;
    todo!("{jobs:?} {limit}")
}
