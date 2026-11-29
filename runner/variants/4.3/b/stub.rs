//! Prove 4.3 (variant b)

use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlVideoElement};

/// Index of the largest (width * height), the first one on ties; None when empty.
pub fn largest(sizes: &[(u32, u32)]) -> Option<usize> {
    todo!("{sizes:?}")
}

/// The largest `<video>` in the page by its video_width * video_height.
pub fn largest_video(doc: &Document) -> Result<Option<HtmlVideoElement>, JsValue> {
    let _ = doc;
    todo!()
}
