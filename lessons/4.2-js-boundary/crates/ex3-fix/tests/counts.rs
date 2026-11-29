#![cfg(target_arch = "wasm32")]
#![allow(dead_code)]
use wasm_bindgen::{JsCast, JsValue};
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
fn plain_object() {
    let out = jsval_fix::count_speakers(vec!["Ana".into(), "Ben".into(), "Ana".into()]).unwrap();
    let ana = js_sys::Reflect::get(&out, &JsValue::from_str("Ana")).unwrap();
    assert_eq!(ana.as_f64(), Some(2.0));
    assert!(!out.is_instance_of::<js_sys::Map>());
    assert_eq!(json(&jsval_fix::count_speakers(Vec::new()).unwrap()), "{}");
}
