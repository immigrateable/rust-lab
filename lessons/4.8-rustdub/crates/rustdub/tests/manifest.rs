fn ext(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ext")
        .join(rel)
}

#[test]
fn manifest_is_complete() {
    let text = std::fs::read_to_string(ext("manifest.json")).unwrap();
    let m: serde_json::Value = serde_json::from_str(&text).expect("manifest.json is valid JSON");
    assert_eq!(m["manifest_version"], 3);
    assert_eq!(m["background"]["service_worker"], "background.js");
    assert_eq!(m["background"]["type"], "module");
    assert_eq!(m["action"]["default_popup"], "popup.html");
    let cs = &m["content_scripts"][0];
    assert_eq!(
        cs["matches"],
        serde_json::json!(["https://www.youtube.com/*"])
    );
    assert_eq!(cs["js"], serde_json::json!(["content.js"]));
    assert!(
        m["permissions"]
            .as_array()
            .is_some_and(|p| p.iter().any(|x| x == "storage"))
    );
    let csp = m["content_security_policy"]["extension_pages"]
        .as_str()
        .unwrap_or("");
    assert!(csp.contains("'wasm-unsafe-eval'"), "{csp}");
    let war = &m["web_accessible_resources"][0];
    assert!(
        war["resources"]
            .as_array()
            .is_some_and(|r| r.iter().any(|x| x == "pkg/*"))
    );
    for f in ["background.js", "content.js", "popup.html", "popup.js"] {
        assert!(ext(f).exists(), "ext/{f} is missing");
    }
    let popup = std::fs::read_to_string(ext("popup.html")).unwrap();
    assert!(
        popup.contains("type=\"file\"") && popup.contains("popup.js"),
        "popup.html needs a file input and popup.js"
    );
}
