mod common;
use common::cue;
use subcore::{Error, from_json, to_json};

#[test]
fn camel_case_json() {
    assert_eq!(
        to_json(&[cue(1_000, 2_500, "Hi \"you\"")]),
        r#"[{"startMs":1000,"endMs":2500,"text":"Hi \"you\""}]"#
    );
    assert_eq!(to_json(&[]), "[]");
}

#[test]
fn reads_back() {
    let cues = vec![cue(0, 1, "a"), cue(2, 3, "b\nc")];
    assert_eq!(from_json(&to_json(&cues)).unwrap(), cues);
    assert!(matches!(
        from_json(r#"[{"start_ms":0,"end_ms":1,"text":"a"}]"#),
        Err(Error::Json(_))
    ));
    assert!(
        from_json("nope")
            .unwrap_err()
            .to_string()
            .starts_with("bad JSON: ")
    );
}
