use serde_json::json;

#[test]
fn builds() {
    let m = variant::manifest("RustDub", "0.2.0", &["https://www.youtube.com/*"]);
    assert_eq!(m["manifest_version"], 3);
    assert_eq!(m["name"], "RustDub");
    assert_eq!(m["version"], "0.2.0");
    assert_eq!(
        m["background"],
        json!({"service_worker": "background.js", "type": "module"})
    );
    assert_eq!(
        m["content_scripts"],
        json!([{"matches": ["https://www.youtube.com/*"], "js": ["content.js"]}])
    );
    assert_eq!(m["permissions"], json!(["storage"]));
    assert_eq!(m["host_permissions"], json!(["https://www.youtube.com/*"]));
}
