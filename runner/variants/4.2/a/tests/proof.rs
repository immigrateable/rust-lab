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
fn sums() {
    assert_eq!(
        variant::total_ms(js(
            r#"[{"startMs":0,"endMs":1500},{"endMs":900,"startMs":400}]"#
        ))
        .unwrap(),
        2000.0
    );
    assert_eq!(variant::total_ms(js("[]")).unwrap(), 0.0);
    assert!(variant::total_ms(js(r#"[{"start":0}]"#)).is_err());
}
