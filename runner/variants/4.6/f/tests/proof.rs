use serde_json::json;
use variant::migrate;

#[test]
fn migrates() {
    let v2 = json!({
        "manifest_version": 2, "name": "RustDub", "version": "1.0",
        "background": {"scripts": ["bg.js"], "persistent": false},
        "browser_action": {"default_title": "RD"},
        "permissions": ["storage", "https://www.youtube.com/*", "tabs", "<all_urls>"],
        "host_permissions": ["https://a.com/*"]
    });
    let m = migrate(&v2).unwrap();
    assert_eq!(m["manifest_version"], 3);
    assert_eq!(m["name"], "RustDub");
    assert_eq!(
        m["background"],
        json!({"service_worker": "bg.js", "type": "module"})
    );
    assert_eq!(m["action"], json!({"default_title": "RD"}));
    assert!(m.get("browser_action").is_none());
    assert_eq!(m["permissions"], json!(["storage", "tabs"]));
    assert_eq!(
        m["host_permissions"],
        json!(["https://a.com/*", "https://www.youtube.com/*", "<all_urls>"])
    );
}

#[test]
fn errors_and_minimal() {
    assert!(migrate(&json!({"background": {"scripts": ["a.js", "b.js"]}})).is_err());
    assert!(migrate(&json!([1])).is_err());
    let m = migrate(&json!({"name": "x"})).unwrap();
    assert_eq!(m, json!({"name": "x", "manifest_version": 3}));
}
