use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::time::{Duration, Instant};
use variant::{Gauge, run_limited};

#[tokio::test(start_paused = true)]
async fn at_most_limit() {
    let g = Arc::new(Gauge::default());
    let start = Instant::now();
    run_limited(Arc::clone(&g), vec![100; 10], 3).await;
    assert_eq!(g.max.load(Ordering::SeqCst), 3);
    assert_eq!(start.elapsed(), Duration::from_millis(400));
}

#[tokio::test(start_paused = true)]
async fn limit_zero_means_one() {
    let g = Arc::new(Gauge::default());
    run_limited(Arc::clone(&g), vec![10; 3], 0).await;
    assert_eq!(g.max.load(Ordering::SeqCst), 1);
}
