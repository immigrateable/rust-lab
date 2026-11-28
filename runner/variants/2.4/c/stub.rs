//! Prove 2.4 (variant c)
//!
//! No `for`, `while` or `loop`: one iterator chain.

/// Each non-blank line is "start-end" in ms, like "1000-2500" (spaces around the line
/// are fine). The first line that isn't gives Err("line N: <the line, trimmed>"), with
/// N counting from 1 and including blank lines.
pub fn parse_ranges(text: &str) -> Result<Vec<(u64, u64)>, String> {
    todo!("{text}")
}
