//! Prove 1.1 (variant a). This doesn't compile. Fix it without copying.

/// Total bytes of all cues.
pub fn total_bytes(cues: Vec<String>) -> usize {
    let mut n = 0;
    for c in cues {
        n += c.len();
    }
    n
}

/// (total bytes, cues joined with "|")
pub fn summary(cues: Vec<String>) -> (usize, String) {
    let total = total_bytes(cues);
    (total, cues.join("|"))
}
