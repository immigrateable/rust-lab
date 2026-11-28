use err_parsons::parse_ms;

#[test]
fn parses() {
    assert_eq!(parse_ms("12,500"), Ok(12_500));
    assert_eq!(parse_ms("7"), Ok(7_000));
}

#[test]
fn bad_numbers_are_errors() {
    assert!(parse_ms("x,1").is_err());
    assert!(parse_ms("1,y").is_err());
}
