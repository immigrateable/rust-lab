//! Prove 5.2 (variant c)

// JS: invoke('get_font') gives the font size and counts one read in Stats;
//     invoke('set_font', { size }) sets it (8..=72, else Err("bad size"));
//     invoke('reads') gives the read count.
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
