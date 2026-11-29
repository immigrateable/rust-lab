use serde_json::json;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn reads_inside_only() {
    let d = temp_dir("tperm-fix");
    std::fs::create_dir_all(d.join("lib")).unwrap();
    std::fs::write(d.join("lib/a.srt"), "inside").unwrap();
    std::fs::write(d.join("secret.txt"), "outside").unwrap();
    let t = testkit::tauri::app(tperm_fix::setup(d.join("lib")));
    assert_eq!(
        t.invoke("read_sub", json!({"name": "a.srt"})),
        Ok(json!("inside"))
    );
    assert_eq!(
        t.invoke("read_sub", json!({"name": "../secret.txt"})),
        Err(json!("../secret.txt: outside the library"))
    );
    let abs = d.join("secret.txt").to_string_lossy().to_string();
    assert_eq!(
        t.invoke("read_sub", json!({"name": abs})),
        Err(json!(format!("{abs}: outside the library")))
    );
    let missing = t
        .invoke("read_sub", json!({"name": "none.srt"}))
        .unwrap_err();
    assert!(
        missing.as_str().unwrap().starts_with("none.srt: "),
        "{missing}"
    );
    std::fs::remove_dir_all(d).unwrap();
}
