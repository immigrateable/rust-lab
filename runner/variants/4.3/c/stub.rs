//! Prove 4.3 (variant c)

use wasm_bindgen::prelude::*;
use web_sys::Element;

/// "rustdub" always, then "rustdub-song" for songs, "rustdub-speaker-<name lowercase>" when a
/// speaker is given, joined by single spaces.
pub fn class_names(song: bool, speaker: Option<&str>) -> String {
    todo!("{song} {speaker:?}")
}

pub fn apply_classes(el: &Element, song: bool, speaker: Option<&str>) -> Result<(), JsValue> {
    let _ = (el, song, speaker);
    todo!()
}
