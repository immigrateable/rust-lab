# 4.3 web-sys and the DOM

**TL;DR:** `web-sys` gives Rust the browser's APIs: `window`, `document`, elements, events, storage. Each API is a Cargo feature you turn on. Calls that can throw return `Result<_, JsValue>`, and you downcast elements with `dyn_into`. Event listeners are Rust closures wrapped in `Closure`, kept alive as long as the listener. Keep the DOM layer thin: decide in plain Rust, then apply in a few web-sys calls.

## The idea

| JavaScript | Rust (web-sys) |
| --- | --- |
| `document` | `web_sys::window()?.document()?` (both Options) |
| `document.querySelector('video')` | `doc.query_selector("video")?` gives `Option<Element>` |
| `el instanceof HTMLVideoElement` | `el.dyn_into::<HtmlVideoElement>()` |
| `el.textContent = 'Hi'` | `el.set_text_content(Some("Hi"))` |
| `el.style.bottom = '10%'` | `el.style().set_property("bottom", "10%")?` |
| `video.addEventListener('timeupdate', f)` | `Closure` + `add_event_listener_with_callback` |
| it just exists | turn on the feature: `features = ["Document", "HtmlVideoElement", ...]` |

## Worked example

```toml
[dependencies]
wasm-bindgen = "=0.2.130"
web-sys = { version = "0.3", features = [
  "Window", "Document", "Element", "HtmlElement", "HtmlVideoElement", "CssStyleDeclaration",
] }
```

```rust
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlElement, HtmlVideoElement};

/// Pure: how far up from the bottom the caption sits, by line count. Tested natively.
pub fn bottom_percent(lines: usize) -> f64 {
    8.0 + 4.0 * lines.saturating_sub(1) as f64
}

/// DOM: the caption box over the first video. Thin: it only applies decisions.
pub fn show_caption(doc: &Document, text: &str) -> Result<HtmlElement, JsValue> {
    let video: HtmlVideoElement = doc
        .query_selector("video")?
        .ok_or("no video")?
        .dyn_into()?;
    let el: HtmlElement = doc.create_element("div")?.dyn_into()?;
    el.set_class_name("rustdub-caption");
    el.set_text_content(Some(text));
    let lines = text.lines().count();
    el.style().set_property("bottom", &format!("{}%", bottom_percent(lines)))?;
    video.parent_element().ok_or("video has no parent")?.append_child(&el)?;
    Ok(el)
}
```

`?` works because `&str` converts into `JsValue`, so `ok_or("no video")?` turns a missing element into an error the caller (and JS) can see.

<!-- second-example -->
Listeners and shared state:

```rust
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, HtmlVideoElement};

/// Pure: remembers what's shown and reports only changes. Tested natively.
#[derive(Default)]
pub struct Overlay {
    shown: Option<String>,
}

impl Overlay {
    pub fn next(&mut self, text: Option<String>) -> Option<Option<String>> {
        if text == self.shown { return None; }
        self.shown = text.clone();
        Some(text)
    }
}

/// DOM: on every timeupdate, look up the text and update the box only when it changed.
pub fn attach(video: &HtmlVideoElement, el: HtmlElement, lookup: impl Fn(f64) -> Option<String> + 'static) -> Result<(), JsValue> {
    let state = Rc::new(RefCell::new(Overlay::default()));
    let v = video.clone();
    let on_time = Closure::<dyn FnMut()>::new(move || {
        if let Some(change) = state.borrow_mut().next(lookup(v.current_time())) {
            el.set_text_content(change.as_deref());
        }
    });
    video.add_event_listener_with_callback("timeupdate", on_time.as_ref().unchecked_ref())?;
    on_time.forget(); // the listener lives as long as the page
    Ok(())
}
```

Node has no DOM, so this course checks DOM code by building it for wasm32 and tests the pure parts natively. You try the DOM layer for real in the extension project.
