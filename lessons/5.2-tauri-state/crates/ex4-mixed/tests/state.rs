use serde_json::json;
use std::sync::{Arc, Mutex};
use tauri::Listener;

/// Records the payloads of every `name` event the app emits.
fn record(t: &testkit::tauri::TestApp, name: &str) -> Arc<Mutex<Vec<serde_json::Value>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s = Arc::clone(&seen);
    t.app.listen_any(name, move |e| {
        s.lock()
            .unwrap()
            .push(serde_json::from_str(e.payload()).unwrap())
    });
    seen
}

#[test]
fn edits_and_undoes() {
    let t = testkit::tauri::app(tstate_mixed::setup);
    let seen = record(&t, "cues-changed");
    assert_eq!(
        t.invoke("set_cues", json!({"cues": ["a", "b"]})),
        Ok(json!(["a", "b"]))
    );
    assert_eq!(
        t.invoke("edit", json!({"index": 1, "text": "B"})),
        Ok(json!(["a", "B"]))
    );
    assert_eq!(
        t.invoke("edit", json!({"index": 5, "text": "x"})),
        Err(json!("no cue 5"))
    );
    assert_eq!(t.invoke("undo", json!({})), Ok(json!(["a", "b"])));
    assert_eq!(t.invoke("undo", json!({})), Ok(json!([])));
    assert_eq!(t.invoke("undo", json!({})), Err(json!("nothing to undo")));
    assert_eq!(t.invoke("cues", json!({})), Ok(json!([])));
    assert_eq!(
        *seen.lock().unwrap(),
        [
            json!(["a", "b"]),
            json!(["a", "B"]),
            json!(["a", "b"]),
            json!([])
        ]
    );
}
