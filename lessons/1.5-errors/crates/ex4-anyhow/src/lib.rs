//! 1.5-ex4 · Fill the gap: errors with context (app code, so anyhow)

use anyhow::{Context, Result, bail};

/// Finds the `volume=N` line in a settings file and returns N (0..=100).
pub fn volume_setting(text: &str) -> Result<u8> {
    let Some(line) = text.lines().find(|l| l.trim_start().starts_with("volume=")) else {
        bail!("no volume setting");
    };
    let value = line.trim().trim_start_matches("volume=");
    let n: u8 = value
        .parse()
        .with_context(|| todo!("the context message for {value:?}"))?;
    if n > 100 {
        bail!("volume {n} is above 100");
    }
    Ok(n)
}
