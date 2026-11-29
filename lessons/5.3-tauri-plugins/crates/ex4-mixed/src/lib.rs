//! 5.3-ex4 · Mixed: a confined library

use std::path::PathBuf;

/// The library folder.
pub struct Library(pub PathBuf);

// Commands (JS names):
// - list_subs() -> names of .srt/.vtt files directly in the library, sorted
// - read_sub({ name }) -> the file's text
// - save_sub({ name, text }) -> writes the file (creating or replacing it)
// Names: a plain file name (no folders, no `..`, not absolute) ending in .srt or .vtt;
// anything else is Err("bad name: <name>"). I/O errors: Err("<name>: <io error>").
pub mod commands {}

/// `dir` is the library folder.
pub fn setup<R: tauri::Runtime>(
    dir: PathBuf,
) -> impl FnOnce(tauri::Builder<R>) -> tauri::Builder<R> {
    move |b| b.manage(Library(dir))
}
