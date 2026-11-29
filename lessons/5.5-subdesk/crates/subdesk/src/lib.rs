//! SubDesk's backend. The commands are in the project brief on the page.

/// Manages the document and registers the commands.
pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
}
