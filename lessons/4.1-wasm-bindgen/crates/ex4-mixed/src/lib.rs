//! 4.1-ex4 · Mixed: an exported player
//!
//! Input: one cue per line, `start|end|text` in milliseconds, e.g. `1000|2500|Hello`.
//! Blank lines are skipped. A line without two `|`, or with a time that isn't a whole number,
//! is an error `line N: bad time` (N counts every line from 1). End before start is
//! `line N: end before start`.
//!
//! JS usage after building:
//!   const p = Player.parse(text);   // throws on bad input
//!   p.textAt(1200);                 // string or undefined
//!   p.count;                        // number of cues

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Player {
    // your fields
}

// Write `#[wasm_bindgen] impl Player { ... }` with `parse`, `text_at` and `count`.
