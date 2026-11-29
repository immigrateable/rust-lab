use variant::Cue;

fn cues() -> Vec<Cue> {
    vec![
        Cue {
            ms: 1,
            text: "a".into(),
        },
        Cue {
            ms: 2,
            text: "say \"hi\"".into(),
        },
    ]
}

#[test]
fn lines() {
    assert_eq!(variant::to_lines(&cues()), "1|a\n2|say \"hi\"\n");
}

#[cfg(feature = "json")]
#[test]
fn json() {
    assert_eq!(
        variant::to_json(&cues()),
        r#"[{"ms":1,"text":"a"},{"ms":2,"text":"say \"hi\""}]"#
    );
}
