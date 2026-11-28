use variant::is_prime;

#[test]
fn small() {
    assert!(!is_prime(0));
    assert!(!is_prime(1));
    assert!(is_prime(2));
    assert!(is_prime(3));
    assert!(!is_prime(4));
}

#[test]
fn larger() {
    assert!(is_prime(97));
    assert!(!is_prime(91));
    assert!(is_prime(1_000_003));
    assert!(!is_prime(1_000_001));
}
