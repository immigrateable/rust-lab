#![cfg(target_arch = "wasm32")]
#![allow(dead_code)]
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;

/// A JS value from JSON text.
fn js(json: &str) -> JsValue {
    js_sys::JSON::parse(json).unwrap()
}

/// JSON.stringify of a JS value.
fn json(v: &JsValue) -> String {
    js_sys::JSON::stringify(v).unwrap().into()
}

/// The message of a thrown JS error.
fn message(e: impl Into<JsValue>) -> String {
    js_sys::Error::from(e.into()).message().into()
}

#[wasm_bindgen_test]
fn ranges() {
    assert_eq!(
        variant::parse_ranges(vec!["100-250".into(), " 0 - 5 ".into()]).unwrap(),
        [150, 5]
    );
    assert_eq!(
        message(variant::parse_ranges(vec!["1-2".into(), "9-3".into()]).unwrap_err()),
        "entry 1: bad range"
    );
    assert_eq!(
        message(variant::parse_ranges(vec!["x".into()]).unwrap_err()),
        "entry 0: bad range"
    );
}
