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
fn totals() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(t.invoke("total", json!({})), Ok(json!(0)));
    assert_eq!(t.invoke("add", json!({"n": 5})), Ok(json!(5)));
    assert_eq!(t.invoke("add", json!({"n": -2})), Ok(json!(3)));
    assert_eq!(t.invoke("total", json!({})), Ok(json!(3)));
    let _ = record(&t, "x");
}
