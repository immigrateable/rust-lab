use std::sync::atomic::{AtomicUsize, Ordering};
use variant::sum_with_progress;

#[test]
fn sums_and_reports() {
    let items: Vec<u32> = (1..=10_000).collect();
    let progress = AtomicUsize::new(0);
    assert_eq!(sum_with_progress(&items, &progress), 50_005_000);
    assert_eq!(progress.load(Ordering::Relaxed), 10_000);
    let p = AtomicUsize::new(7);
    assert_eq!(sum_with_progress(&[], &p), 0);
    assert_eq!(p.load(Ordering::Relaxed), 7);
    assert_eq!(
        sum_with_progress(&[u32::MAX, u32::MAX], &p),
        2 * u64::from(u32::MAX)
    );
}
