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
fn bumps_and_emits() {
    let t = testkit::tauri::app(tstate_fill::setup);
    let seen = record(&t, "count-changed");
    assert_eq!(t.invoke("bump", json!({})), Ok(json!(1)));
    assert_eq!(t.invoke("bump", json!({})), Ok(json!(2)));
    assert_eq!(*seen.lock().unwrap(), [json!(1), json!(2)]);
}
