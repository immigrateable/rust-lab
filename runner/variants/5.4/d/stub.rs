//! Prove 5.4 (variant d)

use serde_json::Value;

pub struct Artifact<'a> {
    /// e.g. "darwin-aarch64"
    pub platform: &'a str,
    pub file: &'a str,
    pub signature: &'a str,
}

/// `{ "version", "notes", "pub_date", "platforms": { <platform>: { "signature", "url" } } }`
/// where url is `<base>/<version>/<file>` (base without a trailing slash). Err("duplicate
/// platform <p>") when two artifacts share a platform; Err("unsigned <p>") for an empty
/// signature.
pub fn manifest(
    version: &str,
    notes: &str,
    pub_date: &str,
    base: &str,
    artifacts: &[Artifact],
) -> Result<Value, String> {
    todo!("{version} {notes} {pub_date} {base} {}", artifacts.len())
}
