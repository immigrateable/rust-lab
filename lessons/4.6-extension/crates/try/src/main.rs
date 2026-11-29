// Try 4.6: run it (`course try`). It checks this manifest the way Chrome would.

const MANIFEST: &str = r#"{
  "manifest_version": 2,
  "name": "RustDub",
  "version": "0.1.0",
  "background": { "scripts": ["background.js"] }
}"#;

fn main() {
    let m: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    let mut errors = Vec::new();
    if m["manifest_version"] != 3 {
        errors.push("The 'manifest_version' key must be present and set to 3.");
    }
    if !m["background"]["scripts"].is_null() {
        errors.push("'background.scripts' requires manifest version of 2 or lower.");
    }
    if !errors.is_empty() {
        panic!(
            "Chrome would refuse to load this extension:\n{}",
            errors.join("\n")
        );
    }
}
