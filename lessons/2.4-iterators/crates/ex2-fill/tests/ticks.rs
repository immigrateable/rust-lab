use iter_fill::{Cue, covered, ticks};

#[test]
fn yields_until_end() {
    assert_eq!(ticks(0, 1_000, 250).collect::<Vec<_>>(), [0, 250, 500, 750]);
    assert_eq!(ticks(100, 400, 150).collect::<Vec<_>>(), [100, 250]);
    assert_eq!(ticks(5, 5, 1).count(), 0);
}

#[test]
fn adapters_work() {
    assert_eq!(ticks(0, 10, 3).sum::<u64>(), 18);
    assert_eq!(ticks(0, u64::MAX / 2, 7).take(3).last(), Some(14));
    let mut t = ticks(0, 2, 1);
    assert_eq!(
        (t.next(), t.next(), t.next(), t.next()),
        (Some(0), Some(1), None, None)
    );
}

#[test]
fn counts_covered_ticks() {
    let cues = [
        Cue {
            start_ms: 0,
            end_ms: 1_000,
        },
        Cue {
            start_ms: 2_000,
            end_ms: 2_600,
        },
    ];
    // ticks 0..2600 every 500: 0 500 | 1000 1500 gap | 2000 2500
    assert_eq!(covered(&cues, 500), 4);
    assert_eq!(covered(&[], 100), 0);
}
