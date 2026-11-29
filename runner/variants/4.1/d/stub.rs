//! Prove 4.1 (variant d)

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Clip {
    start: u32,
    end: u32,
}

impl Clip {
    /// Err("empty name") or Err("end before start").
    pub fn new(name: &str, start: u32, end: u32) -> Result<Clip, String> {
        todo!("{name} {start} {end}")
    }

    /// end - start.
    pub fn length(&self) -> u32 {
        todo!("{} {}", self.start, self.end)
    }
}
