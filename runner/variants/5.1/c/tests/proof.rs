use serde_json::json;

#[test]
fn errors_as_objects() {
    let dir = std::env::temp_dir().join(format!("rustdub-v51c-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a"), "x\ny\n").unwrap();
    let t = testkit::tauri::app(variant::setup);
    assert_eq!(
        t.invoke("load", json!({"path": dir.join("a")})),
        Ok(json!(2))
    );
    let e = t
        .invoke("load", json!({"path": dir.join("none")}))
        .unwrap_err();
    assert_eq!(e["kind"], "notFound");
    assert!(e["message"].as_str().is_some_and(|m| !m.is_empty()));
    assert_eq!(
        t.invoke("load", json!({"path": &dir})).unwrap_err()["kind"],
        "other"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
