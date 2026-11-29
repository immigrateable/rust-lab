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

use tauri::Emitter;

#[test]
fn counts_pings() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(t.invoke("pings", json!({})), Ok(json!(0)));
    t.app.emit("ping", ()).unwrap();
    t.app.emit("ping", ()).unwrap();
    t.app.emit("pong", ()).unwrap();
    assert_eq!(t.invoke("pings", json!({})), Ok(json!(2)));
    let _ = record(&t, "x");
}
