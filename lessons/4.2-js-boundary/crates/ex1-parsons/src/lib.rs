//! 4.2-ex1 · Parsons problem
//!
//! Put these lines inside `shift_cues` in the right order.
//!
//! ```text
//!         c.end_ms = c.end_ms.saturating_add_signed(by);
//!     Ok(serde_wasm_bindgen::to_value(&cues)?)
//!     for c in &mut cues {
//!     }
//!     let mut cues: Vec<Cue> = serde_wasm_bindgen::from_value(cues)?;
//!         c.start_ms = c.start_ms.saturating_add_signed(by);
//! ```

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// JS: `shiftCues([{ startMs, endMs, text }], by)` gives the moved cues.
#[wasm_bindgen(js_name = shiftCues)]
pub fn shift_cues(cues: JsValue, by: i32) -> Result<JsValue, JsError> {
    let _ = (cues, by);
    todo!("arrange the lines above")
}
