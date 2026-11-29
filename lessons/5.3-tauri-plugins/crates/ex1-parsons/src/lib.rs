//! 5.3-ex1 · Parsons problem
//!
//! Put these lines inside `resolve_in` in the right order.
//!
//! ```text
//!     if rel.components().any(|c| matches!(c, Component::ParentDir)) {
//!     Ok(base.join(rel))
//!         return Err("absolute paths are not allowed".into());
//!     let rel = Path::new(name);
//!     }
//!     if rel.is_absolute() {
//!         return Err("`..` is not allowed".into());
//!     }
//! ```

use std::path::{Component, Path, PathBuf};

/// `name` (from the frontend) joined to `base`; Err for absolute paths and for any `..`.
pub fn resolve_in(base: &Path, name: &str) -> Result<PathBuf, String> {
    let _ = (Component::CurDir, PathBuf::new());
    todo!("arrange the lines above: {} {name}", base.display())
}
