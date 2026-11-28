testkit::install_counting_allocator!();

use variant::last_word;

#[test]
fn finds_last() {
    assert_eq!(last_word("buenas noches  "), Some("noches"));
    assert_eq!(last_word("ñandú"), Some("ñandú"));
}

#[test]
fn empty() {
    assert_eq!(last_word("   "), None);
}

#[test]
fn borrowed() {
    let s = "uno dos";
    let (w, allocs) = testkit::count_allocs(|| last_word(s));
    assert_eq!(w.map(str::as_ptr), Some(s[4..].as_ptr()));
    assert_eq!(allocs, 0);
}
