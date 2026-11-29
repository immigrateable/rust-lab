//! 2.7-ex1 · Parsons problem
//!
//! Put these lines inside `load` in the right order.
//!
//! ```text
//!         s.font_size = 16;
//!     Ok(s)
//!     s.lang = s.lang.trim().to_lowercase();
//!     let mut s: Settings = serde_json::from_str(json)?;
//!     if s.font_size == 0 {
//!     }
//! ```

use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Settings {
    pub lang: String,
    #[serde(default)]
    pub font_size: u32,
    #[serde(default)]
    pub shadow: bool,
}

/// Settings from JSON. `lang` is trimmed and lowercased; a missing or zero `font_size`
/// becomes 16.
pub fn load(json: &str) -> Result<Settings, serde_json::Error> {
    todo!("arrange the lines above for {json}")
}
