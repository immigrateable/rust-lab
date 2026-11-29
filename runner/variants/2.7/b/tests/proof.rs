use variant::{Event, parse, texts, total_ms};

const JSON: &str = r#"[
  {"type":"chapter","title":"Intro"},
  {"type":"cue","text":"Hi","ms":1000},
  {"ms":500,"type":"pause"},
  {"type":"cue","ms":250,"text":"Bye"}
]"#;

#[test]
fn reads_each_type() {
    let ev = parse(JSON).unwrap();
    assert_eq!(
        ev[0],
        Event::Chapter {
            title: "Intro".into()
        }
    );
    assert_eq!(ev[2], Event::Pause { ms: 500 });
    assert_eq!(total_ms(&ev), 1_750);
    assert_eq!(texts(&ev), ["Hi", "Bye"]);
}

#[test]
fn unknown_or_missing_type_fails() {
    assert!(parse(r#"[{"type":"song","ms":1}]"#).is_err());
    assert!(parse(r#"[{"ms":1}]"#).is_err());
    assert!(parse(r#"[{"type":"Cue","text":"x","ms":1}]"#).is_err());
}

#[test]
fn empty() {
    assert!(parse("[]").unwrap().is_empty());
}
