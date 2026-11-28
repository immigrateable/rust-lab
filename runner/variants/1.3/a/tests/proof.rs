use variant::Volume;

#[test]
fn range_enforced() {
    assert_eq!(Volume::new(100).map(|v| v.get()), Some(100));
    assert_eq!(Volume::new(101), None);
}

#[test]
fn louder_stops_at_100() {
    let v = Volume::new(90).expect("valid");
    assert_eq!(v.louder(5).get(), 95);
    assert_eq!(v.louder(250).get(), 100);
}
