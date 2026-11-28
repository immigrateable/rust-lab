//! Prove 1.3 (variant a)
//!
//! `Volume` must only ever hold 0..=100. Make the inner value private and add:
//! - `pub fn new(v: u8) -> Option<Volume>` (None above 100)
//! - `pub fn get(&self) -> u8`
//! - `pub fn louder(self, step: u8) -> Volume` (stops at 100, never panics)
//! Keep `#[derive(Debug, Clone, Copy, PartialEq)]`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volume(pub u8);
