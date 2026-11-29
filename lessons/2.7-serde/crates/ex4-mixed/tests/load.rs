use serde_mixed::{Cue, LoadError, Track, load_track, save_track};

fn track(times: &[(u64, u64)]) -> String {
    let cues: Vec<String> = times
        .iter()
        .map(|(s, e)| format!(r#"{{"start_ms":{s},"end_ms":{e},"text":"x"}}"#))
        .collect();
    format!(r#"{{"lang":"en","cues":[{}]}}"#, cues.join(","))
}

#[test]
fn good_track_loads() {
    let t = load_track(&track(&[(0, 1_000), (1_000, 2_000)])).unwrap();
    assert_eq!(t.cues.len(), 2);
}

#[test]
fn json_errors_convert() {
    let e = load_track("{").unwrap_err();
    assert!(matches!(e, LoadError::Json(_)));
    assert!(e.to_string().starts_with("bad JSON: "), "{e}");
}

#[test]
fn checks_in_order() {
    assert!(matches!(load_track(&track(&[])), Err(LoadError::Empty)));
    assert!(matches!(
        load_track(&track(&[(0, 1_000), (2_000, 2_000)])),
        Err(LoadError::BadTiming { index: 1 })
    ));
    assert!(matches!(
        load_track(&track(&[(0, 1_000), (1_500, 2_000), (1_900, 3_000)])),
        Err(LoadError::Overlap { index: 2 })
    ));
}

#[test]
fn messages() {
    assert_eq!(load_track(&track(&[])).unwrap_err().to_string(), "no cues");
    assert_eq!(
        load_track(&track(&[(5, 1)])).unwrap_err().to_string(),
        "cue 0: end is not after start"
    );
    assert_eq!(
        load_track(&track(&[(0, 9), (5, 10)]))
            .unwrap_err()
            .to_string(),
        "cue 1 starts before the previous one ends"
    );
}

#[test]
fn save_then_load() {
    let t = Track {
        lang: "en".into(),
        cues: vec![Cue {
            start_ms: 0,
            end_ms: 500,
            text: "Hi \"you\"".into(),
        }],
    };
    let json = save_track(&t);
    assert!(json.contains('\n'), "pretty-printed");
    assert_eq!(load_track(&json).unwrap(), t);
}
