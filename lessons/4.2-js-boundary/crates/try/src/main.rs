// Try 4.2: run it (`course try`), read the error, guess the fix.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn double(v: JsValue) -> u32 {
    let n: u32 = v.into();
    n * 2
}

fn main() {
    println!("{}", double(JsValue::from(21)));
}
