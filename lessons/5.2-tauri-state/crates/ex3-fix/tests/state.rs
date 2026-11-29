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
fn loads_and_tells_the_frontend() {
    let t = testkit::tauri::app(tstate_fix::setup);
    let seen = record(&t, "track-changed");
    assert_eq!(t.invoke("load", json!({"text": "a\n\nb\nc"})), Ok(json!(3)));
    assert_eq!(*seen.lock().unwrap(), [json!(3)]);
}
