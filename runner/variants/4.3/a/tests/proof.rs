use variant::wrap;

#[test]
fn wraps() {
    assert_eq!(wrap("the quick brown fox", 10), ["the quick", "brown fox"]);
    assert_eq!(wrap("a verylongword b", 4), ["a", "verylongword", "b"]);
    assert!(wrap("   ", 5).is_empty());
}
