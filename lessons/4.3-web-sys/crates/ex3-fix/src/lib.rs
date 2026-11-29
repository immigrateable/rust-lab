//! 4.3-ex3 · Fix the bug
//!
//! Two bugs: a compile error (look at Cargo.toml), then wrong numbers.

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlElement};

/// Pure: where line `line` (0-based) of `lines` sits, as a percent from the bottom:
/// 10% for the first line, rising evenly by 80% / lines per line.
pub fn bottom_percent(line: u32, lines: u32) -> f64 {
    if lines == 0 {
        return 10.0;
    }
    10.0 + f64::from((line / lines) * 80)
}

/// DOM: a positioned caption line.
pub fn place(doc: &Document, text: &str, line: u32, lines: u32) -> Result<HtmlElement, JsValue> {
    let el: HtmlElement = doc.create_element("div")?.dyn_into()?;
    el.set_text_content(Some(text));
    el.style()
        .set_property("bottom", &format!("{}%", bottom_percent(line, lines)))?;
    Ok(el)
}
