use variant::{Millis, Seconds, delay_ms};

#[test]
fn seconds_to_millis() {
    let m: Millis = Seconds(1.5).into();
    assert_eq!(m, Millis(1_500));
    assert_eq!(Millis::from(Seconds(0.0004)), Millis(0));
    assert_eq!(Millis::from(Seconds(0.0006)), Millis(1));
}

#[test]
fn millis_to_seconds() {
    let s: Seconds = Millis(250).into();
    assert_eq!(s, Seconds(0.25));
}

#[test]
fn delay_takes_either() {
    assert_eq!(delay_ms(Seconds(2.0)), 2_000);
    assert_eq!(delay_ms(Millis(40)), 40);
}
