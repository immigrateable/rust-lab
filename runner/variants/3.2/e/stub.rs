//! Prove 3.2 (variant e)

pub struct Args {
    /// Positional, at least one.
    pub files: Vec<String>,
    /// `--exclude <WORD>`, may be given many times; empty when never given.
    pub exclude: Vec<String>,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    todo!("{args:?}")
}
