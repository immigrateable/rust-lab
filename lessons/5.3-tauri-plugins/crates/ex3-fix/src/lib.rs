//! 5.3-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then files outside the library can be read.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// The folder the app's files live in.
pub struct Library(pub PathBuf);

fn inside(base: &Path, name: &str) -> Result<PathBuf, String> {
    let rel = Path::new(name);
    let _ = Component::CurDir;
    Ok(base.join(rel))
}

pub mod commands {
    use super::*;
    use tauri::State;

    /// JS: invoke('read_sub', { name }). The file's text, only from inside the library.
    #[tauri::command]
    pub fn read_sub(name: String, lib: State<'_, Library>) -> Result<String, String> {
        let path = inside(&lib.0, &name)?;
        let text = fs::read_to_string(&path)?;
        Ok(text)
    }
}

/// `dir` is the library folder.
pub fn setup<R: tauri::Runtime>(
    dir: PathBuf,
) -> impl FnOnce(tauri::Builder<R>) -> tauri::Builder<R> {
    move |b| {
        b.manage(Library(dir))
            .invoke_handler(tauri::generate_handler![commands::read_sub])
    }
}
