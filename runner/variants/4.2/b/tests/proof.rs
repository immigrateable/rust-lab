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
fn objects() {
    let v = variant::describe("film".into(), 12, Some("en".into())).unwrap();
    assert_eq!(json(&v), r#"{"name":"film","cueCount":12,"lang":"en"}"#);
    let v = variant::describe("x".into(), 0, None).unwrap();
    assert_eq!(json(&v), r#"{"name":"x","cueCount":0}"#);
}
