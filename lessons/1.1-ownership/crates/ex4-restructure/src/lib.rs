//! 1.1-ex4 · Restructure: move out without copying
//!
//! This doesn't compile (E0507). Restructure it. The tests check that each String is
//! the very same heap buffer afterwards, so copying can't pass.

/// Moves every line longer than `max` bytes out of `lines` into the returned Vec.
/// Both keep their original order.
pub fn take_long(lines: &mut Vec<String>, max: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines.iter() {
        if line.len() > max {
            out.push(*line);
        }
    }
    lines.retain(|l| l.len() <= max);
    out
}
