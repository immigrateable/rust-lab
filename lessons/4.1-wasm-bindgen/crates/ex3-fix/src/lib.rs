//! 4.1-ex3 · Fix the bug
//!
//! Two bugs: the wasm build fails, then a panic on overlapping cues.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Track {
    starts: Vec<u32>,
    ends: Vec<u32>,
    texts: Vec<String>,
}

#[wasm_bindgen]
impl Track {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Track {
        Track {
            starts: Vec::new(),
            ends: Vec::new(),
            texts: Vec::new(),
        }
    }

    pub fn add(&mut self, start: u32, end: u32, text: &str) {
        self.starts.push(start);
        self.ends.push(end);
        self.texts.push(text.to_string());
    }

    /// The text showing at `ms`, if any.
    #[wasm_bindgen(js_name = textAt)]
    pub fn text_at(&self, ms: u32) -> Option<&str> {
        let i = (0..self.starts.len()).find(|&i| self.starts[i] <= ms && ms < self.ends[i])?;
        Some(&self.texts[i])
    }

    /// The silence between cue `i - 1` and cue `i`: 0 when they overlap or `i` is 0.
    #[wasm_bindgen(js_name = gapBefore)]
    pub fn gap_before(&self, i: usize) -> u32 {
        if i == 0 || i >= self.starts.len() {
            return 0;
        }
        self.starts[i] - self.ends[i - 1]
    }
}

impl Default for Track {
    fn default() -> Self {
        Track::new()
    }
}
