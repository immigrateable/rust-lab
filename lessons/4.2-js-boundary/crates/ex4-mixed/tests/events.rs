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

use jsval_mixed::apply_events;

const START: &str = r#"{"playing":false,"positionMs":0,"speed":1}"#;

#[wasm_bindgen_test]
fn applies_in_order() {
    let out = apply_events(js(START), js(r#"[{"type":"play"},{"type":"seek","ms":5000},{"type":"speed","x":1.5},{"type":"pause"},{"type":"play"}]"#)).unwrap();
    assert_eq!(
        json(&out),
        r#"{"playing":true,"positionMs":5000,"speed":1.5}"#
    );
    assert_eq!(json(&apply_events(js(START), js("[]")).unwrap()), START);
}

#[wasm_bindgen_test]
fn errors_throw() {
    assert_eq!(
        message(apply_events(js(START), js(r#"[{"type":"speed","x":0}]"#)).unwrap_err()),
        "bad speed"
    );
    assert!(apply_events(js(START), js(r#"[{"type":"rewind"}]"#)).is_err());
    assert!(apply_events(js(r#"{"playing":true}"#), js("[]")).is_err());
}
