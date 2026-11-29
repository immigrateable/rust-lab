// Try 3.4: run it (`course try`), read the error, guess the fix.

use std::thread;

fn main() {
    let cues = vec!["Hello", "Bye"];
    let handle = thread::spawn(|| {
        println!("{} cues", cues.len());
    });
    handle.join().unwrap();
}
