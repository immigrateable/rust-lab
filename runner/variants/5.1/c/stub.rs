//! Prove 5.1 (variant c)

// JS: invoke('load', { path }) gives the number of lines, or rejects with
//   { kind: 'notFound' | 'other', message: '<io error text>' }.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
