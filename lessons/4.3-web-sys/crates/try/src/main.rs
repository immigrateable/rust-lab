// Try 4.3: run it (`course try`), read the error, guess the fix.

fn main() {
    if let Some(window) = web_sys::window() {
        let doc = window.document();
        println!("{}", doc.is_some());
    }
}
