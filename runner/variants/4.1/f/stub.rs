//! Prove 4.1 (variant f)

use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Srt,
    Vtt,
}

pub fn detect(text: &str) -> Format {
    todo!("{text}")
}
