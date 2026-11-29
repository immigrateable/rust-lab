use serde_json::json;

#[test]
fn shifts_from_js() {
    let t = testkit::tauri::app(tcmd_fill::setup);
    assert_eq!(
        t.invoke(
            "shift_lines",
            json!({"text": "1000|Hi\n200|Yo", "offsetMs": -500})
        ),
        Ok(json!("500|Hi\n0|Yo\n"))
    );
    assert_eq!(
        t.invoke("shift_lines", json!({"text": "1|a\nx|b", "offsetMs": 0})),
        Err(json!("line 2: bad time"))
    );
}
