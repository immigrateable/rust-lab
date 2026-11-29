//! Prove 5.1 (variant f)

// JS: invoke('add', { a, b }), invoke('sub', { a, b }), invoke('div', { a, b }).
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
