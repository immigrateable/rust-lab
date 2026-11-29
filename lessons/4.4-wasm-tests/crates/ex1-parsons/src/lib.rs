//! 4.4-ex1 · Parsons problem
//!
//! Put these lines inside the test `info_object` in the right order.
//!
//! ```text
//!         assert_eq!(json, r#"{"cueCount":2,"first":"a"}"#);
//!         let v = info("a\n\nb").unwrap();
//!         let json: String = js_sys::JSON::stringify(&v).unwrap().into();
//! ```

use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    cue_count: usize,
    first: Option<String>,
}

/// JS: `info("a\nb")` gives `{ cueCount: 2, first: "a" }`.
#[wasm_bindgen]
pub fn info(text: &str) -> Result<JsValue, JsError> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let first = lines.first().map(|l| l.to_string());
    Ok(serde_wasm_bindgen::to_value(&Info {
        cue_count: lines.len(),
        first,
    })?)
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn info_object() {
        todo!("arrange the lines above")
    }
}
