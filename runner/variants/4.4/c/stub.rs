//! Prove 4.4 (variant c): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// Playback speed limited to 0.25..=4.0; NaN gives 1.0.
pub fn clamp_speed(x: f64) -> f64 {
    if x.is_nan() {
        return 1.0;
    }
    x.clamp(0.25, 4.0)
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
