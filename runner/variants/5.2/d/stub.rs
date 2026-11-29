//! Prove 5.2 (variant d)

// JS: invoke('library_info') gives { started: true, books: 3 }.
#[derive(serde::Serialize)]
pub struct Library {
    pub started: bool,
    pub books: u32,
}

pub mod commands {}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
