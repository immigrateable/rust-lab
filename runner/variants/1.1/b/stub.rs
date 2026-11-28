//! Prove 1.1 (variant b). This doesn't compile. Fix it without copying.

/// Removes trailing whitespace from every line, in place. Returns how many lines changed.
pub fn trim_all(lines: &mut [String]) -> usize {
    let mut changed = 0;
    for line in lines.iter() {
        let keep = line.trim_end().len();
        if keep != line.len() {
            line.truncate(keep);
            changed += 1;
        }
    }
    changed
}
