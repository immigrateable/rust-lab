// Try 5.1: run it (`course try`), read the error, guess the fix.

fn greet(name: String) -> String {
    format!("Hello, {name}")
}

fn main() {
    let _builder = tauri::Builder::default().invoke_handler(tauri::generate_handler![greet]);
}
