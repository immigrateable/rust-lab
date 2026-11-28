use std::time::{Duration, Instant};
use variant::missing;

#[test]
fn finds_missing() {
    assert_eq!(missing(&[5, 1, 3, 1], &[3, 9]), [5, 1, 1]);
    assert_eq!(missing(&[1, 2], &[2, 1]), Vec::<u32>::new());
    assert_eq!(missing(&[], &[1]), Vec::<u32>::new());
}

#[test]
fn fast_on_100k() {
    let expected: Vec<u32> = (0..100_000).collect();
    let got: Vec<u32> = (1..100_000).rev().collect();
    let start = Instant::now();
    assert_eq!(missing(&expected, &got), [0]);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}",
        start.elapsed()
    );
}
