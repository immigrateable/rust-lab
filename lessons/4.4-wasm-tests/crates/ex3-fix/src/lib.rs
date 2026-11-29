//! 4.4-ex3 · Fix the bug
//!
//! The code is right; fix its tests. Two bugs: they don't compile for wasm32, then one fails.

use wasm_bindgen::prelude::*;

/// JS: `speaker({ name: "Ana", lines: 3 })` gives `{ name: "ANA", lines: 3 }`.
#[wasm_bindgen]
pub fn speaker(v: &JsValue) -> Result<JsValue, JsError> {
    let name = js_sys::Reflect::get(v, &"name".into())
        .ok()
        .and_then(|n| n.as_string())
        .ok_or_else(|| JsError::new("no name"))?;
    let out = js_sys::Object::new();
    js_sys::Reflect::set(&out, &"name".into(), &name.to_uppercase().into())
        .map_err(|_| JsError::new("set failed"))?;
    let lines = js_sys::Reflect::get(v, &"lines".into()).unwrap_or(JsValue::from(0));
    js_sys::Reflect::set(&out, &"lines".into(), &lines).map_err(|_| JsError::new("set failed"))?;
    Ok(out.into())
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;

    fn js(s: &str) -> JsValue {
        js_sys::JSON::parse(s).unwrap()
    }

    #[wasm_bindgen_test]
    fn uppercases() {
        let out = speaker(&js(r#"{"name":"Ana","lines":3}"#)).unwrap();
        assert_eq!(out, js(r#"{"name":"ANA","lines":3}"#));
    }

    #[wasm_bindgen_test]
    fn needs_a_name() {
        assert!(speaker(&js(r#"{"lines":3}"#)).is_err());
    }
}
