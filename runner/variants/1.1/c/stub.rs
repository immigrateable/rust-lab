//! Prove 1.1 (variant c). This doesn't compile. Fix it without copying.

/// Puts `replacement` in place of the first line and returns the old first line.
/// `None` (and no change) when `lines` is empty.
pub fn replace_first(lines: &mut [String], replacement: String) -> Option<String> {
    if lines.is_empty() {
        return None;
    }
    let old = lines[0];
    lines[0] = replacement;
    Some(old)
}
