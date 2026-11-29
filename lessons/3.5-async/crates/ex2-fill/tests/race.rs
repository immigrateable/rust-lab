use async_fill::{first, within};
use tokio::time::{Duration, Instant};

#[tokio::test(start_paused = true)]
async fn time_limits() {
    assert_eq!(within("hi", 100, 200).await.as_deref(), Some("hi"));
    let start = Instant::now();
    assert_eq!(within("hi", 5_000, 200).await, None);
    assert!(start.elapsed() < Duration::from_millis(300));
}

#[tokio::test(start_paused = true)]
async fn races() {
    assert_eq!(first(("a", 300), ("b", 100)).await, "b");
    assert_eq!(first(("a", 10), ("b", 100)).await, "a");
    let start = Instant::now();
    first(("a", 10_000), ("b", 50)).await;
    assert!(start.elapsed() < Duration::from_millis(100));
}
