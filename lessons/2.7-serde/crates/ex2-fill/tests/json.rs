use serde_fill::{Cue, from_json, to_json};

fn cue(speaker: Option<&str>, tags: &[&str]) -> Cue {
    Cue {
        start_ms: 1_000,
        end_ms: 2_500,
        text: "Hi".to_string(),
        speaker: speaker.map(String::from),
        tags: tags.iter().map(|t| t.to_string()).collect(),
    }
}

#[test]
fn camel_case_and_no_speaker() {
    assert_eq!(
        to_json(&cue(None, &[])),
        r#"{"startMs":1000,"endMs":2500,"text":"Hi","tags":[]}"#
    );
    assert_eq!(
        to_json(&cue(Some("Ana"), &["song"])),
        r#"{"startMs":1000,"endMs":2500,"text":"Hi","speaker":"Ana","tags":["song"]}"#
    );
}

#[test]
fn reads_what_the_player_sends() {
    assert_eq!(
        from_json(r#"{"startMs":1000,"endMs":2500,"text":"Hi"}"#).unwrap(),
        cue(None, &[])
    );
    assert_eq!(
        from_json(r#"{"text":"Hi","speaker":"Ana","endMs":2500,"startMs":1000,"tags":["song"]}"#)
            .unwrap(),
        cue(Some("Ana"), &["song"])
    );
}

#[test]
fn snake_case_keys_are_rejected() {
    assert!(from_json(r#"{"start_ms":1000,"end_ms":2500,"text":"Hi"}"#).is_err());
}
