use basics_parsons::sum_to;

#[test]
fn zero_is_zero() {
    assert_eq!(sum_to(0), 0);
}

#[test]
fn four() {
    assert_eq!(sum_to(4), 10, "1 + 2 + 3 + 4");
}

#[test]
fn hundred() {
    assert_eq!(sum_to(100), 5050);
}
