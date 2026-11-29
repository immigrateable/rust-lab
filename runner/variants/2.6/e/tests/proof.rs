use variant::Doc;

#[test]
fn counts_once_through_shared_refs() {
    let d = Doc::new("one two  three");
    let (a, b) = (&d, &d);
    assert_eq!(a.words(), 3);
    assert_eq!(b.words(), 3);
    assert_eq!(d.computes.get(), 1);
}

#[test]
fn set_text_clears_the_cache() {
    let mut d = Doc::new("a b");
    assert_eq!(d.words(), 2);
    d.set_text("x");
    assert_eq!(d.computes.get(), 1);
    assert_eq!(d.words(), 1);
    assert_eq!(d.words(), 1);
    assert_eq!(d.computes.get(), 2);
}

#[test]
fn empty_text_is_cached_too() {
    let d = Doc::new("   ");
    assert_eq!(d.words(), 0);
    assert_eq!(d.words(), 0);
    assert_eq!(d.computes.get(), 1);
}
