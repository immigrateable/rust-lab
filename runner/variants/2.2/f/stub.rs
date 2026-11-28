//! Prove 2.2 (variant f)
//!
//! - `impl Shift for Cue`: move start and end by `ms`, never below 0.
//! - `impl<T: Shift> Shift for Vec<T>`: shift every item.
//! - `shift_twice`: shift `x` by `ms`, two times, for anything that implements Shift.

pub trait Shift {
    fn shift(&mut self, ms: i64);
}

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
}

pub fn shift_twice<T>(x: &mut T, ms: i64) {
    todo!("{ms}")
}
