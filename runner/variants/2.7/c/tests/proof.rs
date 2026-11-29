use serde_json::{Value, json};
use variant::{count_keys, texts};

fn doc() -> Value {
    serde_json::from_str(
        r#"{
          "title": "Film",
          "text": "top",
          "acts": [
            {"text": "a1", "scenes": [{"text": "s1"}, {"note": {"text": "deep"}}]},
            {"text": 5},
            {"name": "text"}
          ]
        }"#,
    )
    .unwrap()
}

#[test]
fn finds_texts_in_order() {
    assert_eq!(texts(&doc()), ["top", "a1", "s1", "deep"]);
}

#[test]
fn counts_keys() {
    assert_eq!(count_keys(&doc()), 10);
    assert_eq!(count_keys(&json!([1, "x", null])), 0);
}

#[test]
fn scalars() {
    assert!(texts(&json!("text")).is_empty());
    assert!(texts(&json!({"text": null})).is_empty());
}
