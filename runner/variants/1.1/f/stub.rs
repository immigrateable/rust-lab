//! Prove 1.1 (variant f). This doesn't compile. Fix it without copying.

/// The longest speaker name in `lines` ("ANA: hola" has speaker "ANA"); "" when there are none.
/// The first of equally long names wins.
pub fn longest_speaker(lines: &[String]) -> &str {
    let mut best = String::new();
    for line in lines {
        let name = line.split(':').next().unwrap_or("");
        if name.len() > best.len() {
            best = name.to_string();
        }
    }
    &best
}
