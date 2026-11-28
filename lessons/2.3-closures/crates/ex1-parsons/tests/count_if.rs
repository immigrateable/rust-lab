use clo_parsons::count_if;

#[test]
fn counts() {
    assert_eq!(count_if(&[1, 5, 8, 2], |x| *x > 3), 2);
    assert_eq!(
        count_if(&["hola", "sí", "adiós"], |s| s.chars().count() > 2),
        2
    );
    assert_eq!(count_if(&[0u8; 0], |_| true), 0);
}

#[test]
fn captures_a_local() {
    let min = 1_000;
    let durations = [500u64, 1_500, 2_000];
    assert_eq!(count_if(&durations, |d| *d >= min), 2);
}
