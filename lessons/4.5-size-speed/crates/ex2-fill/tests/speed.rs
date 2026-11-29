testkit::install_counting_allocator!();
use testkit::count_allocs;

use speed_fill::{Cue, count_long, join_texts};

fn cues() -> Vec<Cue> {
    ["héllo", "a", "longer text"]
        .iter()
        .map(|t| Cue {
            start_ms: 0,
            end_ms: 1,
            text: t.to_string(),
        })
        .collect()
}

#[test]
fn joins_once() {
    let cues = cues();
    let (s, n) = count_allocs(|| join_texts(&cues));
    assert_eq!(s, "héllo / a / longer text");
    assert_eq!(n, 1);
    assert_eq!(join_texts(&[]), "");
}

#[test]
fn counts_without_allocating() {
    let cues = cues();
    let (k, n) = count_allocs(|| count_long(&cues, 4));
    assert_eq!((k, n), (2, 0));
}
