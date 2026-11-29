use serde_json::json;

#[test]
fn async_command() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(
        t.invoke("slow_upper", json!({"text": "hi"})),
        Ok(json!("HI"))
    );
    let start = std::time::Instant::now();
    assert_eq!(
        t.invoke("slow_upper", json!({"text": "yo", "delayMs": 50})),
        Ok(json!("YO"))
    );
    assert!(start.elapsed() >= std::time::Duration::from_millis(50));
}
