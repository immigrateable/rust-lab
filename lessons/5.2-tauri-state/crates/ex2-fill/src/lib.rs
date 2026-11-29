//! 5.2-ex2 · Fill the gap: state and an event
//!
//! This doesn't compile until you fill in the three `___`.

use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{AppHandle, Emitter, Runtime, State};

#[derive(Default)]
pub struct Counter(pub AtomicU32);

pub mod commands {
    use super::*;

    /// JS: invoke('bump') adds 1, emits "count-changed" with the new value, and returns it.
    #[tauri::command]
    pub fn bump<R: Runtime>(counter: State<'_, ___>, app: AppHandle<R>) -> Result<u32, String> {
        let n = counter.0.fetch_add(1, Ordering::SeqCst) + 1;
        app.___("count-changed", n).map_err(|e| e.to_string())?;
        Ok(n)
    }
}

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(___)
        .invoke_handler(tauri::generate_handler![commands::bump])
}
