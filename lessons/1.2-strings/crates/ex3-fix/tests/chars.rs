use str_fix::first_chars;

#[test]
fn ascii() {
    assert_eq!(first_chars("hello", 2), "he");
}

#[test]
fn spanish() {
    assert_eq!(first_chars("¿Qué tal?", 3), "¿Qu");
}

#[test]
fn emoji_is_one_char() {
    assert_eq!(first_chars("🎬 dub", 1), "🎬");
}

#[test]
fn shorter_than_max() {
    assert_eq!(first_chars("ñu", 5), "ñu");
    assert_eq!(first_chars("ñu", 2), "ñu");
}
