use variant::Clicks;

#[test]
fn doubles() {
    let mut c = Clicks::default();
    assert!(!c.click(1_000.0));
    assert!(c.click(1_250.0));
    assert!(!c.click(1_700.0));
    assert!(c.click(2_000.0));
    assert_eq!(c.count, 4);
}
