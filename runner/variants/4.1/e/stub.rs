//! Prove 4.1 (variant e)

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Track {
    lines: Vec<String>,
}

impl Track {
    /// Empty lines are dropped.
    pub fn from_lines(lines: Vec<String>) -> Track {
        todo!("{lines:?}")
    }

    pub fn get(&self, i: usize) -> Option<String> {
        todo!("{} {i}", self.lines.len())
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
