//! Prove 4.6 (variant f)

use serde_json::Value;

/// MV2 to MV3:
/// - manifest_version 3
/// - background.scripts with exactly one file becomes background { service_worker: file,
///   type: "module" }; more than one file is Err("merge background scripts first")
/// - browser_action is renamed action
/// - permissions entries containing "://" or equal to "<all_urls>" move, in order, to
///   host_permissions (appended to any existing ones); the rest stay
///
/// Everything else is kept. Err("not an object") when the input isn't a JSON object.
pub fn migrate(v2: &Value) -> Result<Value, String> {
    todo!("{v2}")
}
