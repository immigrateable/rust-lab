//! Prove 5.1 (variant b)

// JS: invoke('slow_upper', { text, delayMs }) gives the uppercased text.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
