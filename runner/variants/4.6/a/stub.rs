//! Prove 4.6 (variant a)

use serde_json::Value;

/// `{ manifest_version: 3, name, version, background: { service_worker: "background.js",
/// type: "module" }, content_scripts: [{ matches, js: ["content.js"] }], permissions:
/// ["storage"], host_permissions: matches }`.
pub fn manifest(name: &str, version: &str, matches: &[&str]) -> Value {
    todo!("{name} {version} {matches:?}")
}
