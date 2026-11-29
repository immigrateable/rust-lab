use dom_parsons::line_label;

#[test]
fn labels() {
    assert_eq!(line_label(Some("Ana"), "hi"), "Ana: hi");
    assert_eq!(line_label(None, "hi"), "hi");
    assert_eq!(line_label(Some(""), "hi"), "hi");
}

// Compiles only when `make_line` has its real signature.
#[allow(dead_code)]
fn signature_check(doc: &web_sys::Document) -> Result<web_sys::Element, wasm_bindgen::JsValue> {
    dom_parsons::make_line(doc, None, "x")
}
