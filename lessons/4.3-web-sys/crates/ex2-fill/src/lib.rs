//! 4.3-ex2 · Fill the gap: from the page to a cue
//!
//! This doesn't compile until you fill in the three `___`.

use wasm_bindgen::___;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlVideoElement};

pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Pure: the text showing at `secs` seconds.
pub fn text_at(cues: &[Cue], secs: f64) -> Option<&str> {
    todo!("{} {secs}", cues.len())
}

/// DOM: the text for the first video's current time.
pub fn current_text<'a>(doc: &Document, cues: &'a [Cue]) -> Result<Option<&'a str>, JsValue> {
    let video = doc
        .query_selector("video")?
        .ok_or("no video")?
        .dyn_into::<___>()?;
    Ok(text_at(cues, video.___()))
}
