//! Prove 5.3 (variant c)

use serde_json::Value;

/// `{ "identifier": id, "windows": windows, "permissions": permissions }`.
pub fn capability(id: &str, windows: &[&str], permissions: &[&str]) -> Value {
    todo!("{id} {windows:?} {permissions:?}")
}

/// In this order: "missing identifier" (absent or empty), "no windows" (absent or empty),
/// "duplicate permission <p>" for each repeated entry (once per name, in first-repeat
/// order), "too broad: <p>" for any permission ending in ":default" other than
/// "core:default".
pub fn problems(cap: &Value) -> Vec<String> {
    todo!("{cap}")
}
