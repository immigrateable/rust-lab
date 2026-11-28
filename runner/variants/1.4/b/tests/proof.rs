use std::time::{Duration, Instant};
use variant::first_repeat;

#[test]
fn finds_first_repeat() {
    assert_eq!(first_repeat(&[3, 1, 1, 3]), Some(1));
    assert_eq!(first_repeat(&[1, 2, 3]), None);
    assert_eq!(first_repeat(&[]), None);
}

#[test]
fn fast_on_100k() {
    let mut ids: Vec<u32> = (0..100_000).collect();
    ids.push(99_999);
    let start = Instant::now();
    assert_eq!(first_repeat(&ids), Some(99_999));
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}",
        start.elapsed()
    );
}
