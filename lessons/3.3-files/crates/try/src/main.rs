// Try 3.3: run it (`course try`), read the error, guess the fix.

use std::fs;

fn main() {
    let text = fs::read_to_string("cues.srt");
    for line in text.lines() {
        println!("{line}");
    }
}
