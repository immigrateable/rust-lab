testkit::install_counting_allocator!();
use testkit::count_allocs;

use speed_parsons::{Cue, render_into};

fn cues() -> Vec<Cue> {
    vec![
        Cue {
            start_ms: 0,
            end_ms: 2_000,
            text: "first".into(),
        },
        Cue {
            start_ms: 1_000,
            end_ms: 3_000,
            text: "second".into(),
        },
    ]
}

#[test]
fn renders() {
    let mut out = String::from("old");
    render_into(&mut out, &cues(), 1_500);
    assert_eq!(out, "first\nsecond");
    render_into(&mut out, &cues(), 2_500);
    assert_eq!(out, "second");
    render_into(&mut out, &cues(), 9_000);
    assert_eq!(out, "");
}

#[test]
fn reuses_the_buffer() {
    let cues = cues();
    let mut out = String::new();
    render_into(&mut out, &cues, 1_500);
    let ((), n) = count_allocs(|| render_into(&mut out, &cues, 1_200));
    assert_eq!(n, 0, "no allocation once the buffer is big enough");
}
