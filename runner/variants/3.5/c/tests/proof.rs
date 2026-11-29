use tokio::time::{Duration, Instant};
use variant::fastest;

fn m(v: &[(&str, u64)]) -> Vec<(String, u64)> {
    v.iter().map(|(n, ms)| (n.to_string(), *ms)).collect()
}

#[tokio::test(start_paused = true)]
async fn first_answer_wins() {
    let start = Instant::now();
    assert_eq!(
        fastest(m(&[("eu", 300), ("us", 40), ("asia", 10_000)]))
            .await
            .as_deref(),
        Some("us")
    );
    assert!(start.elapsed() < Duration::from_millis(80));
    assert_eq!(fastest(Vec::new()).await, None);
}
