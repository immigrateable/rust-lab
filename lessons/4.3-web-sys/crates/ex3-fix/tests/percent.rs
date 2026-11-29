use dom_fix::bottom_percent;

#[test]
fn spreads_lines() {
    assert_eq!(bottom_percent(0, 4), 10.0);
    assert_eq!(bottom_percent(1, 4), 30.0);
    assert_eq!(bottom_percent(3, 4), 70.0);
    assert_eq!(bottom_percent(0, 0), 10.0);
}
