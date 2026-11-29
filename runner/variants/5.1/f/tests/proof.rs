use serde_json::json;

#[test]
fn all_registered() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(t.invoke("add", json!({"a": 2, "b": 3})), Ok(json!(5)));
    assert_eq!(t.invoke("sub", json!({"a": 2, "b": 3})), Ok(json!(-1)));
    assert_eq!(t.invoke("div", json!({"a": 7, "b": 2})), Ok(json!(3)));
    assert_eq!(
        t.invoke("div", json!({"a": 7, "b": 0})),
        Err(json!("division by zero"))
    );
    assert!(t.invoke("mul", json!({"a": 1, "b": 1})).is_err());
}
