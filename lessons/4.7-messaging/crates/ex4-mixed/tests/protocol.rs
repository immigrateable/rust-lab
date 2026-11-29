use msg_mixed::{State, handle};

fn state() -> State {
    State {
        offset_ms: 0,
        cues: vec![(0, 1_000, "Hi".into()), (2_000, 3_000, "Bye".into())],
    }
}

#[test]
fn messages() {
    let mut s = state();
    assert_eq!(
        handle(r#"{"type":"textAt","ms":500}"#, &mut s),
        r#"{"text":"Hi"}"#
    );
    assert_eq!(
        handle(r#"{"type":"textAt","ms":1500}"#, &mut s),
        r#"{"text":null}"#
    );
    assert_eq!(
        handle(r#"{"type":"setOffset","ms":1000}"#, &mut s),
        r#"{"ok":true}"#
    );
    assert_eq!(s.offset_ms, 1_000);
    assert_eq!(
        handle(r#"{"ms":3500,"type":"textAt"}"#, &mut s),
        r#"{"text":"Bye"}"#
    );
    assert_eq!(
        handle(r#"{"type":"textAt","ms":200}"#, &mut s),
        r#"{"text":"Hi"}"#
    );
    assert_eq!(
        handle(r#"{"type":"getState"}"#, &mut s),
        r#"{"cues":2,"offsetMs":1000}"#
    );
}

#[test]
fn errors() {
    let mut s = state();
    for bad in [r#"{"type":"rewind"}"#, r#"{"type":"textAt"}"#, "nope"] {
        let r: serde_json::Value = serde_json::from_str(&handle(bad, &mut s)).unwrap();
        assert!(
            r["error"].as_str().is_some_and(|e| !e.is_empty()),
            "{bad}: {r}"
        );
    }
}
