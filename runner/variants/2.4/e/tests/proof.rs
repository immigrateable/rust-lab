use variant::{Cue, merge};

fn track(prefix: &str, starts: &[u64]) -> Vec<Cue> {
    starts
        .iter()
        .enumerate()
        .map(|(i, &start_ms)| Cue {
            start_ms,
            text: format!("{prefix}{i}"),
        })
        .collect()
}

fn texts(cues: &[Cue]) -> Vec<&str> {
    cues.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn interleaves_by_start() {
    let m = merge(
        track("a", &[0, 2_000, 5_000]),
        track("b", &[1_000, 3_000, 4_000, 9_000]),
    );
    assert_eq!(texts(&m), ["a0", "b0", "a1", "b1", "b2", "a2", "b3"]);
}

#[test]
fn ties_take_a_first() {
    let m = merge(track("a", &[100, 100]), track("b", &[100]));
    assert_eq!(texts(&m), ["a0", "a1", "b0"]);
}

#[test]
fn empty_sides() {
    assert_eq!(texts(&merge(track("a", &[1, 2]), vec![])), ["a0", "a1"]);
    assert_eq!(texts(&merge(vec![], track("b", &[3]))), ["b0"]);
    assert!(merge(vec![], vec![]).is_empty());
}
