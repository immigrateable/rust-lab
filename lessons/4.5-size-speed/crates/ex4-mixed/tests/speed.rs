testkit::install_counting_allocator!();
use testkit::count_allocs;

use speed_mixed::{Cue, Index};

fn cue(s: u32, e: u32, t: &str) -> Cue {
    Cue {
        start_ms: s,
        end_ms: e,
        text: t.into(),
    }
}

#[test]
fn looks_up() {
    let idx = Index::build(vec![
        cue(0, 1_000, "a"),
        cue(1_000, 1_500, "b"),
        cue(3_000, 4_000, "c"),
    ])
    .unwrap();
    assert_eq!(idx.text_at(0), Some("a"));
    assert_eq!(idx.text_at(1_000), Some("b"));
    assert_eq!(idx.text_at(2_000), None);
    assert_eq!(idx.text_at(3_999), Some("c"));
    assert_eq!(idx.text_at(4_000), None);
    assert!(Index::build(vec![cue(5, 6, "x"), cue(1, 2, "y")]).is_err());
    assert_eq!(Index::build(Vec::new()).unwrap().text_at(0), None);
}

#[test]
fn big_and_allocation_free() {
    let cues: Vec<Cue> = (0..100_000).map(|i| cue(i * 10, i * 10 + 5, "t")).collect();
    let idx = Index::build(cues).unwrap();
    let (hits, n) = count_allocs(|| {
        (0..1_000u32)
            .filter(|i| idx.text_at(i * 997).is_some())
            .count()
    });
    assert_eq!(n, 0);
    assert_eq!(hits, (0..1_000u32).filter(|i| (i * 997) % 10 < 5).count());
}
