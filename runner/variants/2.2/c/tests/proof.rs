use std::time::{Duration, Instant};
use variant::most_common;

#[test]
fn picks_most_common() {
    assert_eq!(most_common(&["b", "a", "a", "b", "c", "a"]), Some(&"a"));
    assert_eq!(most_common(&[3, 1, 1, 3]), Some(&3));
    assert_eq!(most_common::<u8>(&[]), None);
}

#[test]
fn fast_on_100k() {
    let xs: Vec<u32> = (0..100_000).map(|i| i % 1_000).collect();
    let start = Instant::now();
    assert_eq!(most_common(&xs), Some(&0));
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}",
        start.elapsed()
    );
}
