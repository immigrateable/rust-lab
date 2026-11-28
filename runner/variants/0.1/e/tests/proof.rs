use variant::reverse_digits;

#[test]
fn reverses() {
    assert_eq!(reverse_digits(1230), 321);
    assert_eq!(reverse_digits(98765), 56789);
    assert_eq!(reverse_digits(7), 7);
}

#[test]
fn zero() {
    assert_eq!(reverse_digits(0), 0);
}
