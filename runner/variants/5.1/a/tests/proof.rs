use serde_json::json;

#[test]
fn describes() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(
        t.invoke(
            "describe",
            json!({"track": {"name": "Film", "lang": "en", "cueCount": 12}})
        ),
        Ok(json!({"title": "Film (12 cues)", "lang": "en"}))
    );
    assert!(
        t.invoke("describe", json!({"track": {"name": "x"}}))
            .is_err()
    );
}
