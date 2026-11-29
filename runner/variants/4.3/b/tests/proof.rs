use variant::largest;

#[test]
fn picks_largest() {
    assert_eq!(largest(&[(640, 360), (1920, 1080), (1080, 1920)]), Some(1));
    assert_eq!(largest(&[(0, 0)]), Some(0));
    assert_eq!(largest(&[]), None);
    assert_eq!(largest(&[(u32::MAX, u32::MAX), (1, 1)]), Some(0));
}
