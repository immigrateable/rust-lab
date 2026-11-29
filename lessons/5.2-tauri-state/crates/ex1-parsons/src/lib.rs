//! 5.2-ex1 · Parsons problem
//!
//! Put these lines inside `add_note` in the right order.
//!
//! ```text
//!         list.len()
//!         let mut list = notes.0.lock().unwrap();
//!         list.push(text);
//! ```

use std::sync::Mutex;
use tauri::State;

#[derive(Default)]
pub struct Notes(pub Mutex<Vec<String>>);

pub mod commands {
    use super::*;

    /// JS: invoke('add_note', { text }) gives how many notes there are now.
    #[tauri::command]
    pub fn add_note(text: String, notes: State<'_, Notes>) -> usize {
        todo!("arrange the lines above: {text} {}", notes.0.lock().is_ok())
    }
}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(Notes::default())
        .invoke_handler(tauri::generate_handler![commands::add_note])
}
