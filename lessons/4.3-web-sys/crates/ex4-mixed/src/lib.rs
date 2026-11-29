//! 4.3-ex4 · Mixed: a live caption

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, HtmlVideoElement};

/// What the caption shows now.
#[derive(Default)]
pub struct Overlay {
    shown: Option<String>,
}

impl Overlay {
    /// None when `text` is what's already shown; otherwise remembers it and returns
    /// `Some(text)` (which may be `Some(None)`: clear the caption).
    pub fn next(&mut self, text: Option<String>) -> Option<Option<String>> {
        todo!("{text:?} {:?}", self.shown)
    }
}

/// On every "timeupdate" of `video`, looks up the text for `video.current_time()` and sets
/// `el`'s text, only when it changed. Shares one `Rc<RefCell<Overlay>>` with the listener.
pub fn attach(
    video: &HtmlVideoElement,
    el: HtmlElement,
    lookup: impl Fn(f64) -> Option<String> + 'static,
) -> Result<(), JsValue> {
    let _ = (
        video,
        el,
        lookup,
        Rc::new(RefCell::new(0)),
        JsCast::is_instance_of::<HtmlElement>,
    );
    todo!()
}
