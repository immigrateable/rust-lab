use wasm_fix::Track;

#[test]
fn text_and_gaps() {
    let mut t = Track::new();
    t.add(0, 1_000, "a");
    t.add(1_500, 2_000, "b");
    t.add(1_800, 3_000, "c");
    assert_eq!(t.text_at(1_600).as_deref(), Some("b"));
    assert_eq!(t.text_at(1_200), None);
    assert_eq!(t.gap_before(0), 0);
    assert_eq!(t.gap_before(1), 500);
    assert_eq!(t.gap_before(2), 0);
    assert_eq!(t.gap_before(9), 0);
}
