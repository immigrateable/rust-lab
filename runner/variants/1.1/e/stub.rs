//! Prove 1.1 (variant e). This doesn't compile. Fix it without copying.

/// How many uppercase letters `line` has.
fn capitals(line: String) -> usize {
    line.chars().filter(|c| c.is_uppercase()).count()
}

/// Lines with at least 3 uppercase letters.
pub fn loud_lines(lines: &[String]) -> usize {
    let mut n = 0;
    for line in lines {
        if capitals(*line) >= 3 {
            n += 1;
        }
    }
    n
}
