//! 2.5-ex1 · Parsons problem
//!
//! Put these lines inside `parse_line` in the right order.
//!
//! ```text
//!     if speaker.is_empty() {
//!     Some(Line { speaker, text: text.trim() })
//!     let speaker = speaker.trim();
//!     let (speaker, text) = raw.split_once(':')?;
//!         return None;
//!     }
//! ```

/// One line of a script: both fields point into the text it was parsed from.
#[derive(Debug, PartialEq)]
pub struct Line<'a> {
    pub speaker: &'a str,
    pub text: &'a str,
}

/// `"Ana: hello"` gives speaker `"Ana"`, text `"hello"`, both trimmed. None when there
/// is no `:` or the speaker is blank.
pub fn parse_line(raw: &str) -> Option<Line<'_>> {
    todo!("arrange the lines above for {raw:?}")
}
