//! 2.1-ex4 · Mixed (traits + 1.5 errors)
//!
//! Implement `std::str::FromStr` for `Cue` with `type Err = CueParseError;`.
//! "1500 Hola amigo" (spaces around allowed) parses to
//! `Cue { start_ms: 1500, text: "Hola amigo" }`.
//! - no text after the number: `MissingText`
//! - the number doesn't parse: `BadStart` with the parse error

use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum CueParseError {
    MissingText,
    BadStart(ParseIntError),
}

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub text: String,
}
