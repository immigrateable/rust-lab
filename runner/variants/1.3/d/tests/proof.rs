use variant::Span;

#[test]
fn new_enforces_order() {
    assert_eq!(Span::new(1_000, 2_500).map(|s| s.len()), Some(1_500));
    assert_eq!(Span::new(2_000, 2_000), None);
    assert_eq!(Span::new(3_000, 1_000), None);
}

#[test]
fn shift() {
    let s = Span::new(1_000, 2_000).expect("valid");
    assert_eq!(s.shift(500), Span::new(1_500, 2_500));
    assert_eq!(s.shift(-1_000), Span::new(0, 1_000));
    assert_eq!(s.shift(-1_001), None);
    assert_eq!(s.shift(i64::from(u32::MAX)), None);
}
