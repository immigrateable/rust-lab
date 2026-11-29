use variant::{Cue, Cursor};

fn cue(speaker: &str, text: &str) -> Cue {
    Cue {
        speaker: speaker.to_string(),
        text: text.to_string(),
    }
}

fn text(c: Option<&Cue>) -> Option<&str> {
    c.map(|c| c.text.as_str())
}

#[test]
fn holds_several_results() {
    let cues = [
        cue("Ana", "1"),
        cue("Ben", "2"),
        cue("Ana", "3"),
        cue("Ben", "4"),
    ];
    let mut c = Cursor::new(&cues);
    let a = c.next_by("Ana");
    let b = c.next_by("Ana");
    let d = c.next_by("Ben");
    assert_eq!(text(a), Some("1"));
    assert_eq!(text(b), Some("3"));
    assert_eq!(text(d), Some("4"));
    assert!(c.next_by("Ana").is_none());
}

#[test]
fn none_leaves_the_cursor() {
    let cues = [cue("Ana", "1"), cue("Ben", "2"), cue("Ana", "3")];
    let mut c = Cursor::new(&cues);
    assert_eq!(text(c.next_by("Ana")), Some("1"));
    assert!(c.next_by("Zed").is_none());
    assert_eq!(text(c.next_by("Ben")), Some("2"));
    assert_eq!(text(c.next_by("Ana")), Some("3"));
    assert!(c.next_by("Ana").is_none());
}

#[test]
fn result_outlives_the_cursor() {
    let cues = [cue("Ana", "1")];
    let hit = {
        let mut c = Cursor::new(&cues);
        c.next_by("Ana")
    };
    assert_eq!(text(hit), Some("1"));
}
