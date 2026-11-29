//! 3.3-ex2 · Fill the gap: paths and folders
//!
//! This doesn't compile until you fill in the three `___`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Same folder and name, new extension: ("film/a.srt", "vtt") gives "film/a.vtt".
pub fn out_path(input: &Path, ext: &str) -> PathBuf {
    input.___(ext)
}

/// The .srt and .vtt files directly in `dir`, sorted. Folders and other files are skipped.
pub fn subtitle_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.___();
        let ext = path.extension().and_then(|e| e.to_str());
        if path.is_file() && matches!(ext, Some("srt" | "vtt")) {
            out.push(path);
        }
    }
    out.___();
    Ok(out)
}
