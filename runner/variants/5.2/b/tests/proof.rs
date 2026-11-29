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
fn emits_payload() {
    let t = testkit::tauri::app(variant::setup);
    let seen = record(&t, "saved");
    assert_eq!(t.invoke("save", json!({"name": "a.srt"})), Ok(json!(1)));
    assert_eq!(t.invoke("save", json!({"name": "b.srt"})), Ok(json!(2)));
    assert_eq!(
        *seen.lock().unwrap(),
        [
            json!({"name": "a.srt", "version": 1}),
            json!({"name": "b.srt", "version": 2})
        ]
    );
}
