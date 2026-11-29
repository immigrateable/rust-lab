use serde_json::json;
use variant::{capability, problems};

#[test]
fn builds_and_checks() {
    let c = capability("default", &["main"], &["core:default", "dialog:allow-open"]);
    assert_eq!(
        c,
        json!({"identifier": "default", "windows": ["main"], "permissions": ["core:default", "dialog:allow-open"]})
    );
    assert!(problems(&c).is_empty());
    let bad = json!({"identifier": "", "permissions": ["fs:default", "a:allow-x", "a:allow-x", "fs:default", "a:allow-x"]});
    assert_eq!(
        problems(&bad),
        [
            "missing identifier",
            "no windows",
            "duplicate permission a:allow-x",
            "duplicate permission fs:default",
            "too broad: fs:default"
        ]
    );
}
