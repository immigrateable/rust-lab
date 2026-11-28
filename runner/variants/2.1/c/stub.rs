//! Prove 2.1 (variant c)
//!
//! - `impl Clip for Silence`: its length is the wrapped number of milliseconds.
//! - `impl Clip for Speech`: 300 ms per whitespace-separated word of `text`.
//! - `total_ms`: the sum of `len_ms()` over a mixed list of clips.

pub trait Clip {
    fn len_ms(&self) -> u64;
}

pub struct Silence(pub u64);

pub struct Speech {
    pub text: String,
}

pub fn total_ms(clips: &[Box<dyn Clip>]) -> u64 {
    todo!("{}", clips.len())
}
