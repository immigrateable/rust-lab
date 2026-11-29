use serde_json::json;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn confined_library() {
    let d = temp_dir("tperm-mixed");
    let lib = d.join("lib");
    std::fs::create_dir_all(lib.join("sub")).unwrap();
    std::fs::write(lib.join("b.vtt"), "WEBVTT\n").unwrap();
    std::fs::write(lib.join("notes.txt"), "x").unwrap();
    let t = testkit::tauri::app(tperm_mixed::setup(lib.clone()));
    assert_eq!(
        t.invoke("save_sub", json!({"name": "a.srt", "text": "1\n"})),
        Ok(json!(null))
    );
    assert_eq!(
        t.invoke("list_subs", json!({})),
        Ok(json!(["a.srt", "b.vtt"]))
    );
    assert_eq!(
        t.invoke("read_sub", json!({"name": "a.srt"})),
        Ok(json!("1\n"))
    );
    for bad in [
        "../a.srt",
        "sub/a.srt",
        "notes.txt",
        "/etc/hosts",
        "a.srt/",
        "..",
        "",
    ] {
        assert_eq!(
            t.invoke("save_sub", json!({"name": bad, "text": "x"})),
            Err(json!(format!("bad name: {bad}"))),
            "{bad}"
        );
    }
    assert!(
        t.invoke("read_sub", json!({"name": "none.srt"}))
            .unwrap_err()
            .as_str()
            .unwrap()
            .starts_with("none.srt: ")
    );
    assert!(!d.join("a.srt").exists());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn least_privilege_capability() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/capabilities/default.json");
    let cap: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("capabilities/default.json"))
            .expect("valid JSON");
    assert_eq!(cap["identifier"], "default");
    assert_eq!(cap["windows"], json!(["main"]));
    let mut perms: Vec<String> = cap["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap().to_string())
        .collect();
    perms.sort();
    assert_eq!(
        perms,
        ["core:default", "dialog:allow-open", "dialog:allow-save"]
    );
}
