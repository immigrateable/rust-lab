//! 4.6-ex4 · Mixed: a manifest linter

/// Every problem in an MV3 manifest, in this order (each at most once):
/// - "not JSON: <serde message>" (and nothing else) when it doesn't parse as an object
/// - "manifest_version must be 3"
/// - "name is missing"
/// - "bad version" (1 to 4 dot-separated integers 0..=65535, no leading zeros)
/// - "background.scripts is MV2; use service_worker"
/// - "content script <i> has no matches" (for each content script i, 0-based)
pub fn problems(json: &str) -> Vec<String> {
    todo!("{json}")
}
