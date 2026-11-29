use variant::Throttle;

#[test]
fn throttles() {
    let mut t = Throttle::new(100);
    assert_eq!(t.offer(0, 1), Some(1));
    assert_eq!(t.offer(30, 2), None);
    assert_eq!(t.offer(60, 3), None);
    assert_eq!(t.offer(100, 4), Some(4));
    assert_eq!(t.flush(), None);
    assert_eq!(t.offer(150, 5), None);
    assert_eq!(t.flush(), Some(5));
    assert_eq!(t.flush(), None);
    assert_eq!(t.offer(199, 6), None);
    assert_eq!(t.offer(200, 7), Some(7));
}
