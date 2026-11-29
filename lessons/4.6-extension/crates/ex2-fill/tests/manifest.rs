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
fn mv3_with_worker_and_content_script() {
    let m = manifest();
    assert_eq!(m["manifest_version"], 3);
    assert_eq!(m["background"]["service_worker"], "background.js");
    assert_eq!(m["background"]["type"], "module");
    assert!(m["background"]["scripts"].is_null());
    let cs = &m["content_scripts"][0];
    assert_eq!(
        cs["matches"],
        serde_json::json!(["https://www.youtube.com/*"])
    );
    assert_eq!(cs["js"], serde_json::json!(["content.js"]));
    assert!(exists("background.js") && exists("content.js"));
}
