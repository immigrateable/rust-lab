//! Prove 3.2 (variant c)

/// Names on the command line: "srt", "vtt" (also "webvtt"), "json".
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Srt,
    Vtt,
    Json,
}

/// `--format <NAME>` (required) and `--fallback <NAME>` (optional).
pub struct Args {
    pub format: Format,
    pub fallback: Option<Format>,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    todo!("{args:?}")
}
