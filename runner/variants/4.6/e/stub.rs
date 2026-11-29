//! Prove 4.6 (variant e)

#[derive(Clone, Copy)]
pub enum Part {
    Major,
    Minor,
    Patch,
}

/// Versions are 1 to 4 dot-separated integers 0..=65535 without leading zeros. Missing parts
/// count as 0. The result always has three parts: "1.2" bumped Patch gives "1.2.1"; "1.9.9.4"
/// bumped Minor gives "1.10.0". Err("bad version") for invalid input, Err("too big") when a
/// part would pass 65535.
pub fn bump(version: &str, part: Part) -> Result<String, &'static str> {
    let _ = part;
    todo!("{version}")
}
