use serde_parsons::{Settings, load};

#[test]
fn full_settings() {
    let s = load(r#"{"lang":" EN ","font_size":20,"shadow":true}"#).unwrap();
    assert_eq!(
        s,
        Settings {
            lang: "en".into(),
            font_size: 20,
            shadow: true
        }
    );
}

#[test]
fn defaults_fill_in() {
    let s = load(r#"{"lang":"De"}"#).unwrap();
    assert_eq!(
        s,
        Settings {
            lang: "de".into(),
            font_size: 16,
            shadow: false
        }
    );
    assert_eq!(
        load(r#"{"lang":"fr","font_size":0}"#).unwrap().font_size,
        16
    );
}

#[test]
fn bad_input_is_an_error() {
    assert!(load("not json").is_err());
    assert!(load(r#"{"font_size":12}"#).is_err());
    assert!(load(r#"{"lang":"en","font_size":"big"}"#).is_err());
}
