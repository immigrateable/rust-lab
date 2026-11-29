use async_mixed::gather;
use tokio::time::{Duration, Instant};

fn jobs(v: &[(&str, u64)]) -> Vec<(String, u64)> {
    v.iter().map(|(n, ms)| (n.to_string(), *ms)).collect()
}

#[tokio::test(start_paused = true)]
async fn arrival_order() {
    assert_eq!(
        gather(jobs(&[("a", 30), ("b", 10), ("c", 20)]), 1_000).await,
        ["b", "c", "a"]
    );
}

#[tokio::test(start_paused = true)]
async fn stops_at_the_deadline() {
    let start = Instant::now();
    assert_eq!(
        gather(jobs(&[("a", 30), ("slow", 5_000), ("b", 10)]), 100).await,
        ["b", "a"]
    );
    let took = start.elapsed();
    assert!(
        took >= Duration::from_millis(100) && took < Duration::from_millis(150),
        "{took:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn finishes_early_when_all_done() {
    let start = Instant::now();
    assert_eq!(gather(jobs(&[("x", 10)]), 10_000).await, ["x"]);
    assert!(start.elapsed() < Duration::from_millis(50));
    assert!(gather(Vec::new(), 100).await.is_empty());
}
