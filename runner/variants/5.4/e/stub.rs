//! Prove 5.4 (variant e)

/// `releases` is a JSON array of `{ "version": "x.y.z", "notes": "..." }` in any order.
/// Returns "<version>: <notes>" lines for installed < version, newest first. Releases with
/// a version that isn't x.y.z are skipped. Err with serde's message for bad JSON.
pub fn notes_between(releases: &str, installed: &str) -> Result<Vec<String>, String> {
    todo!("{releases} {installed}")
}
