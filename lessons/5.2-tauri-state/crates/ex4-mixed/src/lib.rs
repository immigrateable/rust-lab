//! 5.2-ex4 · Mixed: an editor with undo

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Runtime, State};

/// The cue texts being edited, with an undo history.
#[derive(Default)]
pub struct Editor {
    pub cues: Vec<String>,
    pub history: Vec<Vec<String>>,
}

// Commands (JS names), each change emitting "cues-changed" with the full list:
// - set_cues({ cues }) replaces the list
// - edit({ index, text }) changes one cue; Err("no cue <index>") when out of range
// - undo() restores the list before the last change; Err("nothing to undo")
// - cues() returns the list
pub mod commands {}

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    let _ = std::marker::PhantomData::<(Mutex<Editor>, AppHandle<R>, &State<'_, ()>)>;
    let _ = <AppHandle<R> as Emitter<R>>::emit::<u8>;
    builder
}
