//! Prove 5.2 (variant b)

// JS: invoke('save', { name }) gives the version; emits "saved" with { name, version }.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
