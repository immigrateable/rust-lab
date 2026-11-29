//! Prove 4.2 (variant c)

use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = titleOf)]
pub fn title_of(meta: &JsValue) -> Option<String> {
    let _ = meta;
    todo!()
}
