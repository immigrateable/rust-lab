use variant::{IMPL, count_words};

#[test]
fn impl_matches_the_build() {
    assert_eq!(
        IMPL,
        if cfg!(feature = "fast") {
            "fast"
        } else {
            "simple"
        }
    );
}

#[test]
fn counts() {
    for (text, n) in [
        ("", 0),
        ("   ", 0),
        ("one", 1),
        (" two  words ", 2),
        ("a\tb\nc\r\nd", 4),
        ("héllo wörld", 2),
    ] {
        assert_eq!(count_words(text), n, "{text:?}");
    }
}
