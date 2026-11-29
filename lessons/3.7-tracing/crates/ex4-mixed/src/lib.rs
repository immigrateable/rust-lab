//! 3.7-ex4 · Mixed: a logged batch job

use std::io;
use std::path::Path;

/// Uppercases every `.txt` file directly in `dir` (sorted) into `<name>.up`.
/// Unreadable files: `error!` with an `error` field, skipped. Empty files: `warn!`, skipped.
/// Each file inside a span named "file" with a `name` field. At the end:
/// `info!(converted, skipped, "done")`. Returns (converted, skipped).
/// Only listing the folder itself can fail.
pub fn upper_dir(dir: &Path) -> io::Result<(usize, usize)> {
    todo!("{}", dir.display())
}
