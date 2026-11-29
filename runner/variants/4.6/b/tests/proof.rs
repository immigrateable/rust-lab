use serde_json::json;
use variant::allow_wasm;

fn csp(mut m: serde_json::Value) -> String {
    allow_wasm(&mut m);
    m["content_security_policy"]["extension_pages"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn adds_once() {
    assert_eq!(
        csp(json!({"name": "x"})),
        "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
    );
    let existing = json!({"content_security_policy": {"extension_pages": "script-src 'self'; object-src 'self'"}});
    assert_eq!(
        csp(existing.clone()),
        "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
    );
    let done = json!({"content_security_policy": {"extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"}});
    assert_eq!(
        csp(done),
        "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
    );
    let no_script = json!({"content_security_policy": {"extension_pages": "object-src 'self'"}});
    assert_eq!(
        csp(no_script),
        "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
    );
    let mut keep = json!({"name": "x", "content_security_policy": {"sandbox": "s"}});
    allow_wasm(&mut keep);
    assert_eq!(keep["name"], "x");
    assert_eq!(keep["content_security_policy"]["sandbox"], "s");
}
