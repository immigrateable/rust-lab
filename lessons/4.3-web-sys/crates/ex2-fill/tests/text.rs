use dom_fill::{Cue, text_at};

#[test]
fn finds_text_by_seconds() {
    let cues = vec![
        Cue {
            start_ms: 0,
            end_ms: 1_500,
            text: "a".into(),
        },
        Cue {
            start_ms: 2_000,
            end_ms: 3_000,
            text: "b".into(),
        },
    ];
    assert_eq!(text_at(&cues, 1.499), Some("a"));
    assert_eq!(text_at(&cues, 1.5), None);
    assert_eq!(text_at(&cues, 2.0), Some("b"));
    assert_eq!(text_at(&[], 0.0), None);
}
