//! Prove 4.1 (variant b)

use wasm_bindgen::prelude::*;

/// JS: `const s = new Style(20); s.fontSize = 100; s.fontSize === 72`.
#[wasm_bindgen]
pub struct Style {
    font_size: u32,
}

impl Style {
    /// Clamped to 8..=72.
    pub fn new(font_size: u32) -> Style {
        todo!("{font_size}")
    }

    pub fn font_size(&self) -> u32 {
        todo!("{}", self.font_size)
    }

    /// Clamped to 8..=72.
    pub fn set_font_size(&mut self, v: u32) {
        todo!("{v}")
    }
}
