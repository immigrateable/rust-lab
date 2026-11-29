use serde_json::json;

#[test]
fn parse_and_total() {
    let t = testkit::tauri::app(tcmd_mixed::setup);
    let cues = t
        .invoke("parse_cues", json!({"text": "0|1000|Hi\n\n1500|2500|Bye"}))
        .unwrap();
    assert_eq!(
        cues,
        json!([{"startMs": 0, "endMs": 1000, "text": "Hi"}, {"startMs": 1500, "endMs": 2500, "text": "Bye"}])
    );
    assert_eq!(t.invoke("total_ms", json!({"cues": cues})), Ok(json!(2000)));
}

#[test]
fn errors_as_messages() {
    let t = testkit::tauri::app(tcmd_mixed::setup);
    assert_eq!(
        t.invoke("parse_cues", json!({"text": "0|1|a\nx|2|b"})),
        Err(json!("line 2: bad cue"))
    );
    assert_eq!(
        t.invoke("parse_cues", json!({"text": "\n"})),
        Err(json!("no cues"))
    );
}
