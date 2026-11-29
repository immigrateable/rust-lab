use tauri::Manager;
use tperm_fill::{Loads, count_cues};

#[test]
fn logic() {
    assert_eq!(
        count_cues("1\n00:00:01,000 --> 00:00:02,000\nhi\n\n2\n00:03 --> 00:04\nyo\n"),
        2
    );
    assert_eq!(count_cues(""), 0);
}

#[test]
fn plugin_sets_up_its_state() {
    let t = testkit::tauri::app(tperm_fill::setup);
    let loads = t.app.try_state::<Loads>();
    assert!(loads.is_some(), "the plugin's setup must manage Loads");
    assert_eq!(
        loads.unwrap().0.load(std::sync::atomic::Ordering::Relaxed),
        0
    );
}
