//! 3.3-ex4 · Mixed: summarize a folder

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// An I/O error and the path it happened on. Display: "<path>: <io error>".
#[derive(Debug)]
pub struct SummaryError {
    pub path: PathBuf,
    pub source: io::Error,
}

// Write `impl fmt::Display for SummaryError` and `impl std::error::Error for SummaryError`.

/// For each `.srt` file directly in `dir`, sorted by name, counts its cues (blocks of non-blank
/// lines) and writes `summary.tsv` into `out_dir` (created if missing): one line
/// "<file name>\t<count>" per file. Returns how many files it summarized.
pub fn summarize(dir: &Path, out_dir: &Path) -> Result<usize, SummaryError> {
    let _ = fmt::Error;
    todo!("{} {}", dir.display(), out_dir.display())
}
