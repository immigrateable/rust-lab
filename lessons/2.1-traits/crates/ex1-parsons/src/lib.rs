//! 2.1-ex1 · Parsons problem
//!
//! Put these lines below `Cue` in the right order and fill the blank (`___`).
//!
//! ```text
//!     }
//!         write!(f, "[{}.{:03}] {}", self.start_ms / 1000, self.start_ms % 1000, self.text)
//! impl fmt::Display for Cue {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::___ {
//! }
//! ```

use std::fmt;

/// A subtitle cue. Displays as "[seconds.millis] text", for example "[1.500] Hola".
pub struct Cue {
    pub start_ms: u64,
    pub text: String,
}
