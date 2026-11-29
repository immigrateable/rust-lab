//! Prove 4.3 (variant d)

use wasm_bindgen::prelude::*;
use web_sys::Element;

#[derive(Default)]
pub struct Clicks {
    pub count: u32,
    last_ms: Option<f64>,
}

impl Clicks {
    /// Records a click at `now_ms`; true when it came within 300 ms of the previous one.
    pub fn click(&mut self, now_ms: f64) -> bool {
        todo!("{now_ms} {:?}", self.last_ms)
    }
}

/// On every click of `el`, calls `clicks.click(event.time_stamp())` and, on a double-click,
/// `on_double()`. The listener lives as long as the page.
pub fn listen(el: &Element, on_double: impl Fn() + 'static) -> Result<(), JsValue> {
    let _ = (el, on_double);
    todo!()
}
