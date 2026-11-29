# 4.2 Data across the JS boundary

**TL;DR:** Simple values cross directly (4.1). Everything else is a `JsValue`, an opaque handle to a JavaScript value. Inspect one with `as_f64`, `as_string` and `js_sys::Reflect`, or, better, convert whole objects and arrays with serde: `serde_wasm_bindgen::from_value` into your structs, `to_value` back out. Return `Result<T, JsError>` so failures become normal JS errors. Crossing copies data, so keep big data on one side and pass small results.

## The idea

| JavaScript | Rust |
| --- | --- |
| any value | `JsValue` |
| `typeof v === 'number'` | `v.as_f64()` gives `Option<f64>` |
| `v.title` | `js_sys::Reflect::get(&v, &"title".into())?` |
| an object `{ startMs: 1000 }` | a struct with `#[derive(Deserialize)]` + `#[serde(rename_all = "camelCase")]` |
| `throw new Error('bad')` | `Err(JsError::new("bad"))` |
| `new Map()` vs `{}` | `to_value` makes Maps from HashMaps; `Serializer::json_compatible()` makes objects |

Cargo.toml adds `serde`, `serde-wasm-bindgen` and `js-sys`; tests use `wasm-bindgen-test`.

## Worked example

```rust
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// JS: shiftCues([{ startMs: 1000, endMs: 2000, text: 'Hi' }], -500)
#[wasm_bindgen(js_name = shiftCues)]
pub fn shift_cues(cues: JsValue, by: i32) -> Result<JsValue, JsError> {
    let mut cues: Vec<Cue> = serde_wasm_bindgen::from_value(cues)?; // wrong shape: thrown Error
    for c in &mut cues {
        c.start_ms = c.start_ms.saturating_add_signed(by);
        c.end_ms = c.end_ms.saturating_add_signed(by);
    }
    Ok(serde_wasm_bindgen::to_value(&cues)?)
}

/// Untyped access, when there is no fixed shape.
#[wasm_bindgen(js_name = titleOf)]
pub fn title_of(meta: &JsValue) -> Option<String> {
    js_sys::Reflect::get(meta, &JsValue::from_str("title")).ok()?.as_string()
}
```

Testing it: tests that touch `JsValue` must run inside wasm. Mark them `#[wasm_bindgen_test]` and run `cargo test --target wasm32-unknown-unknown`; the runner (`wasm-bindgen-test-runner`, from `cargo install wasm-bindgen-cli`) runs them in Node. The course's `.cargo/config.toml` sets the runner for you.

```rust
#![cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn shifts() {
    let input = js_sys::JSON::parse(r#"[{"startMs":1000,"endMs":2000,"text":"Hi"}]"#).unwrap();
    let out = mylib::shift_cues(input, -500).unwrap();
    let text: String = js_sys::JSON::stringify(&out).unwrap().into();
    assert_eq!(text, r#"[{"startMs":500,"endMs":1500,"text":"Hi"}]"#);
}
```

<!-- second-example -->
Maps, tagged events and errors:

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

/// A plain JS object `{ ana: 2, ben: 1 }`, not a Map.
#[wasm_bindgen(js_name = countSpeakers)]
pub fn count_speakers(names: Vec<String>) -> Result<JsValue, JsError> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for n in names {
        *counts.entry(n).or_insert(0) += 1;
    }
    Ok(counts.serialize(&serde_wasm_bindgen::Serializer::json_compatible())?)
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Play,
    Seek { ms: u32 },
}

#[wasm_bindgen(js_name = lastSeek)]
pub fn last_seek(events: JsValue) -> Result<u32, JsError> {
    let events: Vec<Event> = serde_wasm_bindgen::from_value(events)?;
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            Event::Seek { ms } => Some(*ms),
            Event::Play => None,
        })
        .ok_or_else(|| JsError::new("no seek event"))
}
```
