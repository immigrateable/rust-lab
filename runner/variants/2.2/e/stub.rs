//! Prove 2.2 (variant e)
//!
//! For T: PartialOrd + Copy:
//! - `Bounds::new(lo, hi) -> Option<Bounds<T>>`: None unless lo <= hi
//! - `contains(&self, x: T) -> bool`: lo <= x <= hi
//! - `clamp(&self, x: T) -> T`: x moved into the range

#[derive(Debug, PartialEq)]
pub struct Bounds<T> {
    lo: T,
    hi: T,
}
