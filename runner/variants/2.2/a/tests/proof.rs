use variant::clamp_all;

#[test]
fn ints() {
    let mut v = [5u8, 120, 60, 0];
    clamp_all(&mut v, 10, 100);
    assert_eq!(v, [10, 100, 60, 10]);
}

#[test]
fn floats() {
    let mut v = [-0.5, 0.25, 1.5];
    clamp_all(&mut v, 0.0, 1.0);
    assert_eq!(v, [0.0, 0.25, 1.0]);
}
