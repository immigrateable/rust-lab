use variant::{Cue, from_json, to_json};

fn cue(lang: &str, width: u32) -> Cue {
    Cue {
        start_ms: 10,
        end_ms: 20,
        text: "Hi".into(),
        lang: lang.into(),
        cached_width: width,
    }
}

#[test]
fn writes_short_keys() {
    assert_eq!(to_json(&cue("en", 99)), r#"{"s":10,"e":20,"t":"Hi"}"#);
    assert_eq!(
        to_json(&cue("de", 99)),
        r#"{"s":10,"e":20,"t":"Hi","lang":"de"}"#
    );
}

#[test]
fn reads_back() {
    assert_eq!(
        from_json(r#"{"s":10,"e":20,"t":"Hi"}"#).unwrap(),
        cue("en", 0)
    );
    assert_eq!(
        from_json(r#"{"t":"Hi","lang":"de","e":20,"s":10,"cached_width":5}"#).unwrap(),
        cue("de", 0)
    );
    assert!(from_json(r#"{"start_ms":10,"e":20,"t":"Hi"}"#).is_err());
}
