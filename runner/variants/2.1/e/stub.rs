//! Prove 2.1 (variant e)
//!
//! - `impl From<Seconds> for Millis`: Seconds(1.5) -> Millis(1500), rounded to the nearest ms.
//! - `impl From<Millis> for Seconds`: Millis(250) -> Seconds(0.25).
//! - `delay_ms` accepts either type and returns whole milliseconds.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seconds(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Millis(pub u64);

pub fn delay_ms(d: impl Into<Millis>) -> u64 {
    todo!("{}", d.into().0)
}
