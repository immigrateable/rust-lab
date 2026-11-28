use variant::{Cue, gaps, longest_gap};

fn cue(start_ms: u64, end_ms: u64) -> Cue {
    Cue { start_ms, end_ms }
}

#[test]
fn gaps_are_lazy_values() {
    let c = [
        cue(0, 1_000),
        cue(1_400, 2_000),
        cue(1_900, 2_500),
        cue(4_000, 4_100),
    ];
    let mut g = gaps(&c);
    assert_eq!(g.next(), Some(400));
    assert_eq!(g.collect::<Vec<_>>(), [0, 1_500]);
    assert_eq!(gaps(&c).sum::<u64>(), 1_900);
    assert_eq!(gaps(&[cue(0, 5)]).count(), 0);
}

#[test]
fn longest() {
    let c = [cue(0, 100), cue(300, 400), cue(450, 500)];
    assert_eq!(longest_gap(&c), Some(200));
    assert_eq!(longest_gap(&c[..1]), None);
    assert_eq!(longest_gap(&[]), None);
}
