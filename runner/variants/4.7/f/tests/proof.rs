use serde_json::json;
use variant::Dispatcher;

#[test]
fn dispatches() {
    let mut d = Dispatcher::default();
    d.on("ping", Box::new(|_| json!("pong")));
    d.on(
        "double",
        Box::new(|m| json!(m["n"].as_i64().unwrap_or(0) * 2)),
    );
    d.on("ping", Box::new(|_| json!("pong2")));
    assert_eq!(d.dispatch(r#"{"type":"ping"}"#), json!("pong2"));
    assert_eq!(d.dispatch(r#"{"type":"double","n":21}"#), json!(42));
    assert_eq!(
        d.dispatch(r#"{"type":"nope"}"#),
        json!({"error": "unknown type nope"})
    );
    assert_eq!(d.dispatch("{"), json!({"error": "bad JSON"}));
    assert_eq!(d.dispatch(r#"{"type":5}"#), json!({"error": "bad JSON"}));
    assert_eq!(d.dispatch("[1]"), json!({"error": "bad JSON"}));
}
