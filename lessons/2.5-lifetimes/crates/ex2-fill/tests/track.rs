use life_fill::{Cue, Track};

fn cue(start_ms: u64, end_ms: u64, text: &str) -> Cue {
    Cue {
        start_ms,
        end_ms,
        text: text.to_string(),
    }
}

fn cues() -> Vec<Cue> {
    vec![
        cue(0, 1_000, "one"),
        cue(1_000, 2_000, "two"),
        cue(2_500, 3_000, "three"),
    ]
}

#[test]
fn finds_the_cue_at_a_time() {
    let cues = cues();
    let t = Track::new(&cues);
    assert_eq!(t.at(0).map(|c| c.text.as_str()), Some("one"));
    assert_eq!(t.at(1_000).map(|c| c.text.as_str()), Some("two"));
    assert_eq!(t.at(2_999).map(|c| c.text.as_str()), Some("three"));
    assert!(t.at(2_200).is_none());
    assert!(t.at(3_000).is_none());
}

#[test]
fn result_outlives_the_track() {
    let cues = cues();
    let hit = {
        let t = Track::new(&cues);
        t.at(1_500)
    };
    assert_eq!(hit.map(|c| c.text.as_str()), Some("two"));
}

#[test]
fn matching_does_not_keep_the_word() {
    let cues = cues();
    let t = Track::new(&cues);
    let found = {
        let word = String::from("o");
        t.matching(&word)
    };
    assert_eq!(found, ["one", "two"]);
    assert!(t.matching("zzz").is_empty());
}
