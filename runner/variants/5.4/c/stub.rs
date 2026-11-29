//! Prove 5.4 (variant c)

/// Known targets: macOS "app", "dmg"; Windows "msi", "nsis"; Linux "deb", "rpm", "appimage".
/// "all" means every target for that OS. Returns the targets for `os` ("macos", "windows",
/// "linux") in the order given (with "all" expanded in the order listed above, no
/// duplicates), or Err("unknown target <t>") for the first unknown one, or
/// Err("unknown os <os>").
pub fn targets_for(config: &[&str], os: &str) -> Result<Vec<&'static str>, String> {
    todo!("{config:?} {os}")
}
