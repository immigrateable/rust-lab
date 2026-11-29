//! Prove 3.3 (variant b)

use std::io;
use std::path::{Path, PathBuf};

/// Every file below `root` (in subfolders too) whose extension is `ext`, sorted.
pub fn find_files(root: &Path, ext: &str) -> io::Result<Vec<PathBuf>> {
    todo!("{} {ext}", root.display())
}
