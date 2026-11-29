//! Prove 4.4 (variant f): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// How many caption lines `text` needs at `max` characters per line: each `\n`-separated
/// part needs ceil(chars / max) lines, and at least 1. `max` 0 counts as 1.
pub fn line_count(text: &str, max: usize) -> usize {
    let max = max.max(1);
    text.split('\n')
        .map(|part| part.chars().count().div_ceil(max).max(1))
        .sum()
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
