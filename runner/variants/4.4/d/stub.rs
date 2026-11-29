//! Prove 4.4 (variant d): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// The silence between a cue ending at `prev_end` and one starting at `next_start`; 0 when
/// they overlap.
pub fn gap_ms(prev_end: u32, next_start: u32) -> u32 {
    next_start.saturating_sub(prev_end)
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
