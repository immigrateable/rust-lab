//! 5.3-ex2 · Fill the gap: your own plugin
//!
//! This doesn't compile until you fill in the three `___`.

use std::sync::atomic::{AtomicU32, Ordering};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

/// How many times the plugin counted cues.
#[derive(Default)]
pub struct Loads(pub AtomicU32);

/// The plugin's logic, testable on its own.
pub fn count_cues(text: &str) -> usize {
    text.lines().filter(|l| l.contains("-->")).count()
}

mod commands {
    use super::*;

    /// JS: invoke('plugin:subs|count', { text })
    #[tauri::command]
    pub fn count(text: String, loads: State<'_, Loads>) -> usize {
        loads.0.fetch_add(1, Ordering::Relaxed);
        count_cues(&text)
    }
}

/// The `subs` plugin: one command and its own state.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("subs")
        .invoke_handler(tauri::generate_handler![commands::count])
        .setup(|app, _api| {
            app.___(Loads::default());
            Ok(())
        })
        .___()
}

/// The app: uses the plugin.
pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.___(init())
}
