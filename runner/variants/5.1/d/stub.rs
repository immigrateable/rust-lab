//! Prove 5.1 (variant d)

// JS: invoke('format_time', { ms: 62500 }) gives '00:01:02,500';
//     invoke('format_time', { ms: 62500, sep: '.', hours: false }) gives '01:02.500'.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
