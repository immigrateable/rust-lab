//! Prove 3.3 (variant c)

use std::io;
use std::path::Path;

/// Renames `*.from` to `*.to` directly in `dir`, skipping files whose new name exists.
/// Returns the number renamed.
pub fn rename_ext(dir: &Path, from: &str, to: &str) -> io::Result<usize> {
    todo!("{} {from} {to}", dir.display())
}
