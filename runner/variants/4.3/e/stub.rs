//! Prove 4.3 (variant e)

use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

/// 5% of the video height, rounded, clamped to 12..=48 px.
pub fn font_px(video_height: u32) -> u32 {
    todo!("{video_height}")
}

/// Sets `font-size: <font_px>px` and `bottom: <2 * font_px>px` on `el`.
pub fn style_caption(el: &HtmlElement, video_height: u32) -> Result<(), JsValue> {
    let _ = (el, video_height);
    todo!()
}
