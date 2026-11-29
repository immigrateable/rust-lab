use std::sync::atomic::{AtomicU32, Ordering};
use tokio::time::{Duration, Instant};
use variant::{Flaky, get_with_retry};

fn flaky(n: u32) -> Flaky {
    Flaky {
        fail_first: n,
        calls: AtomicU32::new(0),
    }
}

#[tokio::test(start_paused = true)]
async fn retries_with_backoff() {
    let s = flaky(2);
    let start = Instant::now();
    assert_eq!(get_with_retry(&s, 5).await, Ok("ok".to_string()));
    assert_eq!(s.calls.load(Ordering::SeqCst), 3);
    assert_eq!(start.elapsed(), Duration::from_millis(300));
}

#[tokio::test(start_paused = true)]
async fn gives_up() {
    let s = flaky(10);
    let start = Instant::now();
    assert_eq!(get_with_retry(&s, 3).await, Err("failure 3".to_string()));
    assert_eq!(s.calls.load(Ordering::SeqCst), 3);
    assert_eq!(start.elapsed(), Duration::from_millis(300));
    let first = flaky(0);
    assert_eq!(get_with_retry(&first, 1).await, Ok("ok".to_string()));
}
