//! 1.2-ex3 · Fix the bug
//!
//! This compiles, but the tests panic. Find the byte/character mix-up.

/// The first `max` characters (not bytes) of `s`, borrowed. All of `s` if it's shorter.
pub fn first_chars(s: &str, max: usize) -> &str {
    if s.len() <= max { s } else { &s[..max] }
}
