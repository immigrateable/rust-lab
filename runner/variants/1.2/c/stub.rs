//! Prove 1.2 (variant c)

/// Splits "NAME: text" into (Some(name), text), both trimmed and borrowed from `line`.
/// No ':' or an empty name: (None, line trimmed).
pub fn split_speaker(line: &str) -> (Option<&str>, &str) {
    todo!("{line}")
}
