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
fn titles() {
    assert_eq!(
        variant::title_of(&js(r#"{"title":"Film","x":1}"#)).as_deref(),
        Some("Film")
    );
    assert_eq!(variant::title_of(&js(r#"{"title":5}"#)), None);
    assert_eq!(variant::title_of(&js("{}")), None);
    assert_eq!(variant::title_of(&JsValue::NULL), None);
    assert_eq!(variant::title_of(&JsValue::from_str("title")), None);
}
