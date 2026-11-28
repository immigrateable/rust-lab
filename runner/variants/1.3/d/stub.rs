//! Prove 1.3 (variant d)
//!
//! A `Span` must always have `start_ms < end_ms`. Make the fields private and add:
//! - `pub fn new(start_ms: u32, end_ms: u32) -> Option<Span>` (None unless start < end)
//! - `pub fn len(&self) -> u32`
//! - `pub fn shift(self, delta_ms: i64) -> Option<Span>` (None if the start would go below 0
//!   or the end above u32::MAX)
//!
//! Keep `#[derive(Debug, Clone, Copy, PartialEq)]`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub start_ms: u32,
    pub end_ms: u32,
}
