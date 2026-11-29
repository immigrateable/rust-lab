use variant::{Config, load};

fn cfg(lang: &str, font_size: u32, offset_ms: i64, formats: &[&str]) -> Config {
    Config {
        lang: lang.into(),
        font_size,
        offset_ms,
        formats: formats.iter().map(|f| f.to_string()).collect(),
    }
}

#[test]
fn empty_object_is_all_defaults() {
    assert_eq!(load("{}").unwrap(), cfg("en", 16, 0, &["srt"]));
}

#[test]
fn given_fields_win() {
    assert_eq!(
        load(r#"{"offset_ms":-250,"formats":["vtt","srt"]}"#).unwrap(),
        cfg("en", 16, -250, &["vtt", "srt"])
    );
    assert_eq!(
        load(r#"{"lang":"de","font_size":20,"offset_ms":5,"formats":[]}"#).unwrap(),
        cfg("de", 20, 5, &[])
    );
}

#[test]
fn errors() {
    assert!(load(r#"{"font_size":-1}"#).is_err());
    assert!(load("5").is_err());
    assert!(load("").is_err());
}
