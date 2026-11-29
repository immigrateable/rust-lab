//! Prove 3.3 (variant f)

use std::io;
use std::path::Path;

/// Merges the sorted lines of `a` and `b` into `out` (created or replaced), each line ending
/// in "\n". On equal lines, `a`'s comes first.
pub fn merge_sorted(a: &Path, b: &Path, out: &Path) -> io::Result<()> {
    todo!("{} {} {}", a.display(), b.display(), out.display())
}
