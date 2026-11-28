//! 1.2-ex2 · Fill the gap

/// Cleans one subtitle line: trims both ends, then removes a leading "- " speaker dash.
/// Borrows from `line`; never allocates.
pub fn cue_text(line: &str) -> &str {
    let trimmed: &str = todo!("trim both ends of {line:?}");
    let dash: &str = todo!("the speaker-dash prefix, including its space");
    trimmed.strip_prefix(dash).unwrap_or(trimmed)
}
