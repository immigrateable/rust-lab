use async_fix::load_three;
use tokio::time::{Duration, Instant};

#[tokio::test(start_paused = true)]
async fn loads_together() {
    let start = Instant::now();
    assert_eq!(
        load_three("a", "b", "c").await.unwrap(),
        ["<a>", "<b>", "<c>"]
    );
    assert!(
        start.elapsed() < Duration::from_millis(150),
        "took {:?}",
        start.elapsed()
    );
}

#[tokio::test(start_paused = true)]
async fn errors() {
    assert_eq!(
        load_three("a", "", "c").await,
        Err("empty name".to_string())
    );
}
