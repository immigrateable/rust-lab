use variant::digit_sum;

#[test]
fn zero() {
    assert_eq!(digit_sum(0), 0);
}

#[test]
fn several_digits() {
    assert_eq!(digit_sum(1907), 17);
    assert_eq!(digit_sum(u64::MAX), 87);
}
