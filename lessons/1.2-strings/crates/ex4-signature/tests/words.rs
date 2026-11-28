use str_words::long_words;

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(long_words("año sol día luna", 4), ["luna"]);
    assert_eq!(
        long_words("año sol día luna", 3),
        ["año", "sol", "día", "luna"]
    );
}

#[test]
fn any_whitespace() {
    assert_eq!(long_words("a\tbb\n  ccc", 2), ["bb", "ccc"]);
}

#[test]
fn slices_point_into_text() {
    let text = "dubbing works well";
    let start = text.as_ptr() as usize;
    for w in long_words(text, 1) {
        let p = w.as_ptr() as usize;
        assert!(
            p >= start && p < start + text.len(),
            "{w:?} must borrow from text"
        );
    }
}
