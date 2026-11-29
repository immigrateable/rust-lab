use tokio::time::{Duration, Instant};
use variant::{TimedOut, with_limit};

#[tokio::test(start_paused = true)]
async fn limits() {
    assert_eq!(with_limit("abc", 100).await, Ok("ABC".to_string()));
    let start = Instant::now();
    assert_eq!(
        with_limit("a-very-long-name", 50).await,
        Err(TimedOut { after_ms: 50 })
    );
    assert!(start.elapsed() < Duration::from_millis(80));
}
