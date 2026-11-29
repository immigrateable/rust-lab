use tauri::Manager;
use variant::{Notes, add_note};

#[test]
fn plugin_and_logic() {
    let t = testkit::tauri::app(variant::setup);
    let notes = t
        .app
        .try_state::<Notes>()
        .expect("the plugin manages Notes");
    assert_eq!(add_note(&notes, " hi "), 1);
    assert_eq!(add_note(&notes, "  "), 1);
    assert_eq!(add_note(&notes, "yo"), 2);
    assert_eq!(*notes.0.lock().unwrap(), ["hi", "yo"]);
}
