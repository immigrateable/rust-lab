//! Prove 5.2 (variant f)

// JS: invoke('process', { items }) gives the uppercased items; emits "progress" after each.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
