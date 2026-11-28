//! Prove 1.7 (variant f). The code is correct: write the tests.

/// Byte index where a subtitle line should wrap: the last space at or before `max` bytes.
/// `None` if the line already fits (`len <= max`) or has no space early enough.
pub fn wrap_point(line: &str, max: usize) -> Option<usize> {
    if line.len() <= max {
        return None;
    }
    line.char_indices()
        .take_while(|&(i, _)| i <= max)
        .filter(|&(_, c)| c == ' ')
        .map(|(i, _)| i)
        .last()
}
