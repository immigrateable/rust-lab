use basics_fix::{countdown, total_ms};

#[test]
fn small_total() {
    assert_eq!(total_ms(3, 1500), 4500);
}

#[test]
fn big_total_does_not_overflow() {
    assert_eq!(total_ms(100_000, 100_000), 10_000_000_000);
}

#[test]
fn countdown_steps() {
    assert_eq!(countdown(0), 0);
    assert_eq!(countdown(7), 7);
}
