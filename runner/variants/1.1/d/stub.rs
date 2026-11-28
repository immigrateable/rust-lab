//! Prove 1.1 (variant d). This doesn't compile. Fix it without copying.

/// Pushes `end` onto `lines` and returns the byte length of the first line (0 if there was none).
pub fn close_with(lines: &mut Vec<String>, end: String) -> usize {
    let first = lines.first();
    lines.push(end);
    first.map_or(0, |f| f.len())
}
