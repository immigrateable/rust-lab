//! Prove 3.2 (variant d)

pub struct Args {
    /// `--font-size <N>`, 8 to 72, default 16.
    pub font_size: u8,
    /// `--lines <N>`, 1 to 3, optional.
    pub lines: Option<u8>,
}

pub fn parse(args: &[&str]) -> Result<Args, clap::Error> {
    todo!("{args:?}")
}
