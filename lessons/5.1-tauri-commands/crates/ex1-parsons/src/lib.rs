//! 5.1-ex1 · Parsons problem
//!
//! Put these lines in the right places: two above the functions, one inside `setup`.
//!
//! ```text
//!     builder.invoke_handler(tauri::generate_handler![commands::word_count, commands::shout])
//!     #[tauri::command]
//!     #[tauri::command]
//! ```

pub mod commands {
    /// JS: invoke('word_count', { text })
    pub fn word_count(text: String) -> usize {
        text.split_whitespace().count()
    }

    /// JS: invoke('shout', { text })
    pub fn shout(text: String) -> String {
        text.to_uppercase()
    }
}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    todo!("arrange the lines above")
}
