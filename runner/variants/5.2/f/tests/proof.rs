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
fn reports_progress() {
    let t = testkit::tauri::app(variant::setup);
    let seen = record(&t, "progress");
    assert_eq!(
        t.invoke("process", json!({"items": ["a", "b", "c"]})),
        Ok(json!(["A", "B", "C"]))
    );
    assert_eq!(
        *seen.lock().unwrap(),
        [
            json!({"done": 1, "total": 3}),
            json!({"done": 2, "total": 3}),
            json!({"done": 3, "total": 3})
        ]
    );
    assert_eq!(t.invoke("process", json!({"items": []})), Ok(json!([])));
}
