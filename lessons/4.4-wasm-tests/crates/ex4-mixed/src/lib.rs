//! 4.4-ex4 · Mixed: tests that catch bugs, on both targets

/// True when two cues share any moment: [a_start, a_end) and [b_start, b_end) intersect.
/// Cues that only touch (one ends exactly when the other starts) don't overlap.
pub fn overlaps(a: (u32, u32), b: (u32, u32)) -> bool {
    a.0 < b.1 && b.0 < a.1
}

/// Indexes of cues that overlap the cue right after them.
pub fn overlapping(cues: &[(u32, u32)]) -> Vec<usize> {
    cues.windows(2)
        .enumerate()
        .filter(|(_, w)| overlaps(w[0], w[1]))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    // Your tests here. Each one runs natively and in wasm.
}
