//! Prove 4.7 (variant b)

use serde_json::Value;

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub font_size: u32,
    pub enabled: bool,
    pub offset_ms: i32,
}

/// `stored` is the result of `chrome.storage.local.get('settings')`'s `settings` value:
/// - null/missing: defaults (24, true, 0)
/// - v2 (has `"version": 2`): `{fontSize, enabled, offsetMs}`, each missing key defaulted
/// - v1 (no version): `{size, off}` where `off: true` means disabled; offset 0
///
/// Values of the wrong type count as missing.
pub fn read_settings(stored: &Value) -> Settings {
    todo!("{stored}")
}
