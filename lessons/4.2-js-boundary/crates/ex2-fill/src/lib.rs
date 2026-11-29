//! 4.2-ex2 · Fill the gap: looking at JS values
//!
//! This doesn't compile until you fill in the three `___`.

use wasm_bindgen::prelude::*;

/// "number", "text" or "other".
#[wasm_bindgen]
pub fn kind(v: &JsValue) -> String {
    if v.___().is_some() {
        "number".into()
    } else if v.___().is_some() {
        "text".into()
    } else {
        "other".into()
    }
}

/// `n` when it's above 0; otherwise a JS Error "must be positive".
#[wasm_bindgen]
pub fn positive(n: f64) -> Result<f64, ___> {
    if n > 0.0 {
        Ok(n)
    } else {
        Err(JsError::new("must be positive"))
    }
}
