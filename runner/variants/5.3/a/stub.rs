//! Prove 5.3 (variant a)

use std::path::{Path, PathBuf};

/// The canonical path of `base/name`, or Err("outside") when it resolves outside the
/// canonical `base` (through `..`, an absolute name or a symlink), or Err("missing") when it
/// doesn't exist.
pub fn confine(base: &Path, name: &str) -> Result<PathBuf, &'static str> {
    todo!("{} {name}", base.display())
}
