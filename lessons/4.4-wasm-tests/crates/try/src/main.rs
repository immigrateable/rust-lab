// Try 4.4: run it (`course try`), read the error, guess the fix.
// This test uses JsValue, so it must run inside wasm, not as a plain #[test].

use wasm_bindgen::JsValue;

#[wasm_bindgen_test]
fn js_strings_are_strings() {
    assert!(JsValue::from_str("hi").is_string());
}

fn main() {
    println!("tests live in `cargo test --target wasm32-unknown-unknown`");
}
