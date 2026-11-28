use variant::Bounds;

#[test]
fn ints() {
    let b = Bounds::new(50u32, 200).expect("valid");
    assert!(b.contains(50) && b.contains(200) && !b.contains(201));
    assert_eq!((b.clamp(10), b.clamp(120), b.clamp(900)), (50, 120, 200));
    assert_eq!(Bounds::new(5u32, 4), None);
}

#[test]
fn floats() {
    let b = Bounds::new(0.0, 1.0).expect("valid");
    assert!(b.contains(0.5) && !b.contains(-0.1));
    assert_eq!(b.clamp(1.7), 1.0);
    assert!(Bounds::new(f64::NAN, 1.0).is_none());
}
