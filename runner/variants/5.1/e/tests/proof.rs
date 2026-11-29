use serde_json::json;

#[test]
fn snake_case_args() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(
        t.invoke(
            "make_cue",
            json!({"start_ms": 1_000, "end_ms": 62_500, "text": "Hi"})
        ),
        Ok(json!({"start": "00:00:01,000", "end": "00:01:02,500", "text": "Hi"}))
    );
    assert!(
        t.invoke("make_cue", json!({"startMs": 1, "endMs": 2, "text": "x"}))
            .is_err()
    );
}
