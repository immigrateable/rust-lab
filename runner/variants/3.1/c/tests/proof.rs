use variant::Line;

#[test]
fn text_always() {
    assert_eq!(Line::new("a b c").text, "a b c");
}

#[cfg(feature = "stats")]
#[test]
fn words_with_stats() {
    assert_eq!(Line::new("a b  c").words, 3);
    assert_eq!(Line::new("").words, 0);
}
