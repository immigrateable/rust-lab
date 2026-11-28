//! Prove 1.5 (variant e)

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub volume: u8,
    pub speed: u16,
}

/// Reads `volume=<u8>` and `speed=<u16>` lines (any order; blank lines and unknown keys ignored).
/// - a key never given: error "missing volume" / "missing speed"
/// - a value that doesn't parse: the parse error with context `line <n> "<the line>"` (1-based)
pub fn load(text: &str) -> anyhow::Result<Settings> {
    todo!("{text}")
}
