//! Prove 4.4 (variant a): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// "HH:MM:SS,mmm".
pub fn srt_time(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1_000 % 60,
        ms % 1_000
    )
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
