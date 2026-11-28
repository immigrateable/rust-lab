//! Prove 1.5 (variant c)

/// Reads n from a first line `COUNT=n`.
/// - empty text: error "empty file"
/// - first line not starting with "COUNT=": error "expected COUNT= on line 1"
/// - bad n: the parse error with context `cue count line "<the line>"`
pub fn cue_count(text: &str) -> anyhow::Result<usize> {
    todo!("{text}")
}
