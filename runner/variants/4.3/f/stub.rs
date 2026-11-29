//! Prove 4.3 (variant f)

use wasm_bindgen::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Settings {
    /// key `size`, default 24
    pub size: u32,
    /// key `on`, "true"/"false", default true
    pub on: bool,
}

/// Unknown keys and bad values are ignored (the default stays).
pub fn parse_settings(text: &str) -> Settings {
    todo!("{text}")
}

/// `parse_settings` of `localStorage.getItem("rustdub")`, or the defaults when missing.
pub fn load_settings() -> Result<Settings, JsValue> {
    todo!()
}
