use serde_fix::{Kind, count, load};

const JSON: &str = r#"{
  "lang": "en",
  "cues": [
    {"text": "Hello", "kind": "dialogue"},
    {"text": "La la la", "kind": "song"},
    {"text": "Bye", "kind": "dialogue"}
  ]
}"#;

#[test]
fn loads_real_data() {
    let t = load(JSON).unwrap();
    assert_eq!(t.lang, "en");
    assert_eq!(t.cues.len(), 3);
    assert_eq!(t.cues[1].text, "La la la");
    assert_eq!(count(&t, Kind::Dialogue), 2);
    assert_eq!(count(&t, Kind::Song), 1);
}

#[test]
fn unknown_kind_is_an_error() {
    assert!(load(r#"{"lang":"en","cues":[{"text":"x","kind":"sfx"}]}"#).is_err());
}
