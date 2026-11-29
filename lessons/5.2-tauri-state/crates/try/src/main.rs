// Try 5.2: run it (`course try`), read the error, guess the fix.

use std::cell::RefCell;

#[derive(Default)]
struct Notes(RefCell<Vec<String>>);

fn main() {
    let _builder = tauri::Builder::default().manage(Notes::default());
}
