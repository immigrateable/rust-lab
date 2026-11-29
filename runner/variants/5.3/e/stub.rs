//! Prove 5.3 (variant e)

use std::path::PathBuf;

pub struct Folder(pub PathBuf);

// JS: invoke('save_text', { name, text }). Rules, checked in this order:
// - name must be a plain file name (no folders, no `..`, not absolute): Err("bad name")
// - extension srt, vtt or txt: Err("bad extension")
// - text at most 100 * 1024 bytes: Err("too big")
// then write it (replacing), Ok(bytes written). I/O errors: their text.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(
    dir: PathBuf,
) -> impl FnOnce(tauri::Builder<R>) -> tauri::Builder<R> {
    move |b| b.manage(Folder(dir))
}
