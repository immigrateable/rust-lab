//! Prove 5.2 (variant a)

// JS: invoke('add', { n }) gives the new total; invoke('total') gives the total.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
