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
fn two_states() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(t.invoke("get_font", json!({})), Ok(json!(24)));
    assert_eq!(t.invoke("set_font", json!({"size": 30})), Ok(json!(null)));
    assert_eq!(
        t.invoke("set_font", json!({"size": 100})),
        Err(json!("bad size"))
    );
    assert_eq!(t.invoke("get_font", json!({})), Ok(json!(30)));
    assert_eq!(t.invoke("reads", json!({})), Ok(json!(2)));
    let _ = record(&t, "x");
}
