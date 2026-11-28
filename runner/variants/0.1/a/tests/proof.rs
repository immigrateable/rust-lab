use variant::collatz_steps;

#[test]
fn one_takes_no_steps() {
    assert_eq!(collatz_steps(1), 0);
}

#[test]
fn six_takes_eight() {
    assert_eq!(collatz_steps(6), 8);
}

#[test]
fn twenty_seven_takes_111() {
    assert_eq!(collatz_steps(27), 111);
}
