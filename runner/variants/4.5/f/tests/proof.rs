testkit::install_counting_allocator!();
use testkit::count_allocs;

#[test]
fn finds() {
    let cues = [(0, 10), (10, 15), (30, 40)];
    assert_eq!(variant::at(&cues, 10), Some(1));
    assert_eq!(variant::at(&cues, 20), None);
    assert_eq!(variant::at(&cues, 39), Some(2));
    assert_eq!(variant::at(&[], 0), None);
}

#[test]
fn fast_on_big_input() {
    let cues: Vec<(u32, u32)> = (0..100_000).map(|i| (i * 10, i * 10 + 5)).collect();
    let start = std::time::Instant::now();
    let (hits, n) = count_allocs(|| {
        (0..200_000u32)
            .filter(|i| variant::at(&cues, i * 5).is_some())
            .count()
    });
    assert_eq!(n, 0);
    assert_eq!(hits, 100_000);
    assert!(
        start.elapsed() < std::time::Duration::from_secs(2),
        "too slow: use a binary search"
    );
}
