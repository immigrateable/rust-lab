//! Prove 3.2 (variant a)

pub struct Args {
    /// The file to read (positional, required).
    pub input: String,
    /// `--speed <x>`: playback speed, default 1.0.
    pub speed: f64,
    /// `--lang <code>` or `-l <code>`: default "en".
    pub lang: String,
    /// `--dry-run`: change nothing.
    pub dry_run: bool,
    /// `-v`, repeatable: `-vv` is 2.
    pub verbose: u8,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    todo!("{args:?}")
}
