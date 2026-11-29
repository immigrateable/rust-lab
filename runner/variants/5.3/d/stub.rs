//! Prove 5.3 (variant d)

use std::sync::Mutex;
use tauri::Runtime;
use tauri::plugin::TauriPlugin;

#[derive(Default)]
pub struct Notes(pub Mutex<Vec<String>>);

/// Adds a trimmed note (blank ones are ignored); returns the count.
pub fn add_note(notes: &Notes, text: &str) -> usize {
    todo!("{} {text}", notes.0.lock().is_ok())
}

/// The plugin "notes": manages `Notes::default()` in its setup and offers a command
/// `add` (JS: invoke('plugin:notes|add', { text })) that calls `add_note`.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    todo!()
}

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
