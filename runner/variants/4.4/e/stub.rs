//! Prove 4.4 (variant e): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// A time at `speed` (2.0 plays twice as fast): ms / speed, rounded to the nearest ms.
/// None when speed isn't above 0.
pub fn retime(ms: u32, speed: f64) -> Option<u32> {
    if speed <= 0.0 || speed.is_nan() {
        return None;
    }
    Some((f64::from(ms) / speed).round() as u32)
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
