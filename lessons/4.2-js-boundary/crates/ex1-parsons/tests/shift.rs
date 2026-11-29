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
fn shifts_and_clamps() {
    let out = jsval_parsons::shift_cues(
        js(r#"[{"startMs":1000,"endMs":2000,"text":"Hi"},{"text":"a","endMs":300,"startMs":100}]"#),
        -500,
    )
    .unwrap();
    assert_eq!(
        json(&out),
        r#"[{"startMs":500,"endMs":1500,"text":"Hi"},{"startMs":0,"endMs":0,"text":"a"}]"#
    );
}

#[wasm_bindgen_test]
fn bad_shape_throws() {
    let err = jsval_parsons::shift_cues(js(r#"[{"startMs":"soon"}]"#), 0).unwrap_err();
    assert!(!message(err).is_empty());
}
