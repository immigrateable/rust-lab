//! Prove 5.1 (variant a)

// JS: invoke('describe', { track: { name: 'Film', lang: 'en', cueCount: 12 } })
//   gives { title: 'Film (12 cues)', lang: 'en' }
pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
