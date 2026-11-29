//! Prove 2.5 (variant d)
//!
//! No `String`, `to_owned`, `to_string`, `clone` or `format!`: every field is a slice of `src`.

/// `title`: the text after `WEBVTT` on the first line, without a leading `-` and spaces
/// ("" when there is none). `lang`: the value of a `Language:` header line, trimmed.
pub struct Header {
    pub title: ___,
    pub lang: ___,
}

/// The header is everything before the first blank line (`"\n\n"`), the body everything
/// after it ("" when there is no blank line). None when the first line doesn't start with
/// `WEBVTT`.
pub fn split_header(src: &str) -> Option<(Header, &str)> {
    todo!("{src}")
}
