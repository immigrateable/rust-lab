#[test]
fn seconds() {
    assert_eq!(variant::durations_s("1000|2500\nx|1\n0|250\n"), [1.5, 0.25]);
    assert!(variant::durations_s("").is_empty());
}
