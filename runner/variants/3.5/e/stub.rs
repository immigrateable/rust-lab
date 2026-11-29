//! Prove 3.5 (variant e)

use std::sync::atomic::{AtomicU32, Ordering};

/// Fails its first `fail_first` calls, then answers "ok".
pub struct Flaky {
    pub fail_first: u32,
    pub calls: AtomicU32,
}

impl Flaky {
    pub async fn get(&self) -> Result<String, String> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if n <= self.fail_first {
            Err(format!("failure {n}"))
        } else {
            Ok("ok".to_string())
        }
    }
}

pub async fn get_with_retry(server: &Flaky, max_tries: u32) -> Result<String, String> {
    let _ = server;
    todo!("{max_tries}")
}
