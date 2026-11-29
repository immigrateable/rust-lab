//! 3.5-ex4 · Mixed: gather with a deadline

/// For each (name, delay_ms), a spawned task waits delay_ms, then sends name through a
/// channel. Returns the names in arrival order: all of them, or those that arrived within
/// `limit_ms` of the call.
pub async fn gather(jobs: Vec<(String, u64)>, limit_ms: u64) -> Vec<String> {
    todo!("{jobs:?} {limit_ms}")
}
