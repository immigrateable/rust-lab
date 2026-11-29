//! 5.2-ex3 · Fix the bug
//!
//! Two bugs, both at run time: state not managed, then a missing event.

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Runtime, State};

#[derive(Default)]
pub struct Track {
    pub lines: Vec<String>,
}

pub mod commands {
    use super::*;

    /// JS: invoke('load', { text }) keeps the non-blank lines, emits "trackChanged" with the
    /// line count, and returns it.
    #[tauri::command]
    pub fn load<R: Runtime>(
        text: String,
        track: State<'_, Mutex<Track>>,
        app: AppHandle<R>,
    ) -> Result<usize, String> {
        let count = {
            let mut t = track.lock().map_err(|e| e.to_string())?;
            t.lines = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(String::from)
                .collect();
            t.lines.len()
        };
        app.emit("trackChanged", count).map_err(|e| e.to_string())?;
        Ok(count)
    }
}

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(Track::default())
        .invoke_handler(tauri::generate_handler![commands::load])
}
