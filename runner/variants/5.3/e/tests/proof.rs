use serde_json::json;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn saves_safely() {
    let d = temp_dir("v53e");
    let t = testkit::tauri::app(variant::setup(d.clone()));
    assert_eq!(
        t.invoke("save_text", json!({"name": "a.srt", "text": "hello"})),
        Ok(json!(5))
    );
    assert_eq!(std::fs::read_to_string(d.join("a.srt")).unwrap(), "hello");
    assert_eq!(
        t.invoke("save_text", json!({"name": "../a.srt", "text": "x"})),
        Err(json!("bad name"))
    );
    assert_eq!(
        t.invoke("save_text", json!({"name": "x/a.srt", "text": "x"})),
        Err(json!("bad name"))
    );
    assert_eq!(
        t.invoke("save_text", json!({"name": "a.exe", "text": "x"})),
        Err(json!("bad extension"))
    );
    assert_eq!(
        t.invoke(
            "save_text",
            json!({"name": "big.txt", "text": "x".repeat(100 * 1024 + 1)})
        ),
        Err(json!("too big"))
    );
    assert_eq!(
        t.invoke(
            "save_text",
            json!({"name": "ok.txt", "text": "x".repeat(100 * 1024)})
        ),
        Ok(json!(102400))
    );
    std::fs::remove_dir_all(d).unwrap();
}
