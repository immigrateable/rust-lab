use serde_json::json;

#[test]
fn optional_args() {
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(
        t.invoke("format_time", json!({"ms": 62_500})),
        Ok(json!("00:01:02,500"))
    );
    assert_eq!(
        t.invoke(
            "format_time",
            json!({"ms": 62_500, "sep": ".", "hours": false})
        ),
        Ok(json!("01:02.500"))
    );
    assert_eq!(
        t.invoke("format_time", json!({"ms": 3_725_004, "hours": true})),
        Ok(json!("01:02:05,004"))
    );
    assert!(t.invoke("format_time", json!({})).is_err());
}
