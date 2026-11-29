//! 3.7-ex2 · Fill the gap: fields and levels
//!
//! This doesn't compile until you fill in the three `___`.

use std::path::Path;
use tracing::{debug, info};

/// "loaded" at info with path (Display), cues and offset (Debug); then "details" at debug.
pub fn report(path: &Path, cues: usize, offset: Option<i64>) {
    info!(path = ___path.display(), cues, offset = ___offset, "loaded");
    ___!(cues, "details");
}
