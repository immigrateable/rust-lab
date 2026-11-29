use serde_json::json;

#[test]
fn reads_and_shifts() {
    let dir = std::env::temp_dir().join(format!("rustdub-tcmd-fix-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("a.txt");
    std::fs::write(&p, "1000|Hi\nnote\n").unwrap();
    let t = testkit::tauri::app(tcmd_fix::setup);
    let path = p.to_string_lossy();
    assert_eq!(
        t.invoke("read_shifted", json!({"path": path, "offsetMs": 250})),
        Ok(json!("1250|Hi\nnote\n"))
    );
    let err = t
        .invoke(
            "read_shifted",
            json!({"path": dir.join("none").to_string_lossy(), "offsetMs": 0}),
        )
        .unwrap_err();
    assert!(err.as_str().is_some_and(|m| !m.is_empty()), "{err}");
    std::fs::remove_dir_all(dir).unwrap();
}
