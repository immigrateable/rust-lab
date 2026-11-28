//! 1.3-ex4 · Make invalid states unrepresentable
//!
//! A `Cue` must always have `start_ms < end_ms`. Right now anyone outside this crate can
//! build `Cue { start_ms: 9, end_ms: 1, .. }` or change a field later.
//!
//! Change it so that:
//! - the fields are private;
//! - `Cue::new(start_ms, end_ms, text) -> Option<Cue>` returns `None` unless start < end;
//! - getters `start_ms()`, `end_ms()`, `text()` (returns `&str`) and `duration_ms()` exist.
//!
//! The files in `checks/` must then fail to compile. `course check` tests that.

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}
