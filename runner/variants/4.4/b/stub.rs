//! Prove 4.4 (variant b): the code is right; write tests that run natively and in
//! wasm and catch at least 70% of injected bugs.

/// "MM:SS.mmm" to milliseconds; None for anything else (seconds must be below 60).
pub fn parse_ms(s: &str) -> Option<u64> {
    let (mm, rest) = s.split_once(':')?;
    let (ss, ms) = rest.split_once('.')?;
    let (mm, ss, ms): (u64, u64, u64) = (mm.parse().ok()?, ss.parse().ok()?, ms.parse().ok()?);
    if ss >= 60 || ms >= 1_000 {
        return None;
    }
    Some(mm * 60_000 + ss * 1_000 + ms)
}

#[cfg(test)]
mod tests {
    // Your tests here.
}
