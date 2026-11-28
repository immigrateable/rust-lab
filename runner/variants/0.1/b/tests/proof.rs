use variant::is_leap_year;

#[test]
fn ordinary_years() {
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(2023));
}

#[test]
fn centuries() {
    assert!(!is_leap_year(1900));
    assert!(is_leap_year(2000));
}
