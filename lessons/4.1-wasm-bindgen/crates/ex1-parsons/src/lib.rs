//! 4.1-ex1 · Parsons problem
//!
//! Put these lines after `Timer`, in the right order.
//!
//! ```text
//!     pub fn apply(&self, ms: u32) -> u32 {
//! }
//!         Timer { offset_ms }
//! impl Timer {
//!     #[wasm_bindgen(constructor)]
//!         (i64::from(ms) + i64::from(self.offset_ms)).clamp(0, i64::from(u32::MAX)) as u32
//!     }
//! #[wasm_bindgen]
//!     pub fn new(offset_ms: i32) -> Timer {
//!     }
//! ```

use wasm_bindgen::prelude::*;

/// A fixed offset applied to cue times. JS: `new Timer(250).apply(1000) === 1250`.
#[wasm_bindgen]
pub struct Timer {
    offset_ms: i32,
}
