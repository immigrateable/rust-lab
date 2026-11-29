//! Prove 3.2 (variant f)

/// "<number><unit>" with unit ms, s or m, to milliseconds rounded to the nearest whole ms.
/// The number may have a fraction. Anything else is an Err with a short message.
pub fn parse_duration(s: &str) -> Result<u64, String> {
    todo!("{s}")
}

pub struct Args {
    /// `--delay <DURATION>`, required.
    pub delay: u64,
    /// `--gap <DURATION>`, default 0.
    pub gap: u64,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    todo!("{args:?}")
}
