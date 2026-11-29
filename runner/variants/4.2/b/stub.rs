//! Prove 4.2 (variant b)

use wasm_bindgen::prelude::*;

/// JS: `describe("film", 12, "en")` gives `{name: "film", cueCount: 12, lang: "en"}`;
/// `describe("film", 0, undefined)` gives `{name: "film", cueCount: 0}`.
#[wasm_bindgen]
pub fn describe(name: String, cue_count: u32, lang: Option<String>) -> Result<JsValue, JsError> {
    todo!("{name} {cue_count} {lang:?}")
}
