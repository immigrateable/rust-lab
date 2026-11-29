//! Prove 4.3 (variant a)

use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};

/// Words in order, greedily packed into lines of at most `max` chars (a longer word gets its
/// own line).
pub fn wrap(text: &str, max: usize) -> Vec<String> {
    todo!("{text} {max}")
}

/// Replaces `el`'s content with the wrapped lines, each in its own `<div>`.
pub fn show(doc: &Document, el: &Element, text: &str, max: usize) -> Result<(), JsValue> {
    let _ = (doc, el, text, max);
    todo!()
}
