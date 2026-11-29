use tokio::time::{Duration, Instant};
use variant::fetch_all;

#[tokio::test(start_paused = true)]
async fn concurrent_and_ordered() {
    let names: Vec<String> = ["long-name", "a", "mid"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let start = Instant::now();
    assert_eq!(fetch_all(names).await, ["LONG-NAME", "A", "MID"]);
    let took = start.elapsed();
    assert!(took < Duration::from_millis(100), "{took:?}");
    assert!(fetch_all(Vec::new()).await.is_empty());
}
