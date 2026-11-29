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

use jsval_fill::{kind, positive};

#[wasm_bindgen_test]
fn kinds() {
    assert_eq!(kind(&JsValue::from(3.5)), "number");
    assert_eq!(kind(&JsValue::from_str("hi")), "text");
    assert_eq!(kind(&js("[1]")), "other");
    assert_eq!(kind(&JsValue::UNDEFINED), "other");
}

#[wasm_bindgen_test]
fn errors() {
    assert_eq!(positive(2.0).unwrap(), 2.0);
    assert_eq!(message(positive(0.0).unwrap_err()), "must be positive");
}
