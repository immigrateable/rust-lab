use async_parsons::total;
use tokio::time::{Duration, Instant};

#[tokio::test(start_paused = true)]
async fn all_at_once() {
    let names: Vec<String> = ["a.srt", "bb.vtt", "c"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let start = Instant::now();
    assert_eq!(total(names).await, 12);
    assert!(
        start.elapsed() < Duration::from_millis(150),
        "took {:?}: run the fetches together",
        start.elapsed()
    );
    assert_eq!(total(Vec::new()).await, 0);
}
