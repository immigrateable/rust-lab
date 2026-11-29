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
fn array() {
    let a = variant::texts(js(r#"[{"text":"a"},{"text":"  "},{"text":"b","x":1}]"#)).unwrap();
    assert_eq!(json(&a), r#"["a","b"]"#);
    assert!(variant::texts(js(r#"[{"t":"a"}]"#)).is_err());
}
