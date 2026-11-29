//! 4.2-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then a Map where JS expects an object.

use std::collections::HashMap;
use wasm_bindgen::prelude::*;

/// JS: `countSpeakers(['Ana', 'Ben', 'Ana'])` gives `{ Ana: 2, Ben: 1 }`.
#[wasm_bindgen(js_name = countSpeakers)]
pub fn count_speakers(names: Vec<String>) -> Result<JsValue, String> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for n in names {
        *counts.entry(n).or_insert(0) += 1;
    }
    Ok(serde_wasm_bindgen::to_value(&counts)?)
}
