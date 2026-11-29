/// ext/manifest.json, parsed.
fn manifest() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/ext/manifest.json");
    let text = std::fs::read_to_string(path).expect("ext/manifest.json exists");
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("manifest.json is not valid JSON: {e}"))
}

fn exists(rel: &str) -> bool {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ext")
        .join(rel)
        .exists()
}

#[test]
fn module_worker() {
    let m = manifest();
    assert!(
        m["background"]["scripts"].is_null(),
        "MV3 has no background.scripts"
    );
    assert_eq!(m["background"]["service_worker"], "background.js");
    assert_eq!(m["background"]["type"], "module");
}

#[test]
fn wasm_allowed() {
    let m = manifest();
    let csp = m["content_security_policy"]["extension_pages"]
        .as_str()
        .unwrap_or("");
    assert!(
        csp.contains("'wasm-unsafe-eval'") && csp.contains("script-src 'self'"),
        "{csp}"
    );
    assert!(!csp.contains("'unsafe-eval'") || csp.contains("'wasm-unsafe-eval'"));
    assert!(
        !csp.replace("'wasm-unsafe-eval'", "")
            .contains("unsafe-eval"),
        "don't allow eval: {csp}"
    );
    let war = &m["web_accessible_resources"][0];
    assert!(
        war["resources"]
            .as_array()
            .is_some_and(|r| r.iter().any(|x| x == "pkg/*")),
        "{war}"
    );
    assert_eq!(
        war["matches"],
        serde_json::json!(["https://www.youtube.com/*"])
    );
    assert!(exists("background.js"));
}
