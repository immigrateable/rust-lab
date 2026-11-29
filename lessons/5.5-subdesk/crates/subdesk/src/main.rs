// SubDesk: the app shell. Your work is in lib.rs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    subdesk::setup(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("error while running SubDesk");
}
