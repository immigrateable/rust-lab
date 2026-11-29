//! Prove 2.5 (variant b)
//!
//! No `split_whitespace`, `split(`, `String` or `Vec`: slice the text yourself.

/// The words of a text (runs of non-whitespace), without copying them.
pub struct Words<'a> {
    rest: &'a str,
}

pub fn words(text: &str) -> Words<'_> {
    Words { rest: text }
}

impl<'a> Iterator for Words<'a> {
    type Item = ___;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("{}", self.rest)
    }
}
