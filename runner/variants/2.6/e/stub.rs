//! Prove 2.6 (variant e)

use std::cell::Cell;

pub struct Doc {
    text: String,
    /// How many times `words` really counted. The tests read it.
    pub computes: Cell<u32>,
    // add the cache here
}

impl Doc {
    pub fn new(text: &str) -> Doc {
        todo!("{text}")
    }

    /// The number of whitespace-separated words. Counts on the first call only (adding 1 to
    /// `computes`); later calls return the remembered number.
    pub fn words(&self) -> usize {
        todo!("{}", self.text)
    }

    /// Replaces the text. The next `words` counts again.
    pub fn set_text(&mut self, text: &str) {
        todo!("{text}")
    }
}
