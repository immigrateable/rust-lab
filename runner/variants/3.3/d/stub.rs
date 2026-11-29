//! Prove 3.3 (variant d)

use std::io;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub struct Config {
    /// key `lang`, default "en"
    pub lang: String,
    /// key `font_size`, default 16
    pub font_size: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            lang: "en".to_string(),
            font_size: 16,
        }
    }
}

pub fn load_config(path: &Path) -> io::Result<Config> {
    todo!("{}", path.display())
}
