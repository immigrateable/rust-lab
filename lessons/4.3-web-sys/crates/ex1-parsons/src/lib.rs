//! 4.3-ex1 · Parsons problem
//!
//! Put these lines into the two functions below, in the right order: three belong in
//! `line_label`, four in `make_line`.
//!
//! ```text
//!         None => text.to_string(),
//!     match speaker.filter(|s| !s.is_empty()) {
//!     }
//!         Some(s) => format!("{s}: {text}"),
//!     el.set_text_content(Some(&line_label(speaker, text)));
//!     Ok(el)
//!     let el = doc.create_element("div")?;
//!     el.set_class_name("rustdub-line");
//! ```

use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};

/// "Ana: hi" with a speaker, "hi" without one; an empty speaker counts as none.
pub fn line_label(speaker: Option<&str>, text: &str) -> String {
    todo!("arrange the lines above: {speaker:?} {text}")
}

/// A `<div class="rustdub-line">` holding the label.
pub fn make_line(doc: &Document, speaker: Option<&str>, text: &str) -> Result<Element, JsValue> {
    let _ = (doc, speaker, text);
    todo!("arrange the lines above")
}
