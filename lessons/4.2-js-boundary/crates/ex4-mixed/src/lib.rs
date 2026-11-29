//! 4.2-ex4 · Mixed: a player state machine for JS
//!
//! State (JS object): `{ playing: bool, positionMs: number, speed: number }`.
//! Events (JS array of objects with a "type"):
//!   `{type: "play"}`, `{type: "pause"}`, `{type: "seek", ms}` (sets positionMs),
//!   `{type: "speed", x}` (sets speed; x must be above 0, otherwise throw "bad speed").
//! Anything else throws.

use wasm_bindgen::prelude::*;

/// JS: `applyEvents(state, events)` gives the new state.
#[wasm_bindgen(js_name = applyEvents)]
pub fn apply_events(state: JsValue, events: JsValue) -> Result<JsValue, JsError> {
    let _ = (state, events);
    todo!()
}
