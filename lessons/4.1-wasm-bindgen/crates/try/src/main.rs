// Try 4.1: run it (`course try`), read the error, guess the fix.

use wasm_bindgen::prelude::*;

pub struct Cue {
    pub ms: u32,
    pub text: String,
}

#[wasm_bindgen]
pub fn first_cue(text: &str) -> Cue {
    Cue {
        ms: 0,
        text: text.to_string(),
    }
}

fn main() {
    println!("{}", first_cue("Hi").text);
}
