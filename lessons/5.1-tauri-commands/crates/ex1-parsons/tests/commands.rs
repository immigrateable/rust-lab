use serde_json::json;

#[test]
fn invoke_both() {
    let t = testkit::tauri::app(tcmd_parsons::setup);
    assert_eq!(
        t.invoke("word_count", json!({"text": "a b  c"})),
        Ok(json!(3))
    );
    assert_eq!(t.invoke("shout", json!({"text": "hi"})), Ok(json!("HI")));
    assert!(t.invoke("whisper", json!({"text": "hi"})).is_err());
}
