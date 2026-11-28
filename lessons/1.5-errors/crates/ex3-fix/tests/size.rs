use err_unwraps::{SizeError, parse_size};

#[test]
fn parses() {
    assert_eq!(parse_size("1920x1080"), Ok((1920, 1080)));
}

#[test]
fn missing_x() {
    assert_eq!(parse_size("1920*1080"), Err(SizeError::MissingX));
}

#[test]
fn bad_number_message() {
    let e = parse_size("19ax10").unwrap_err();
    assert_eq!(e.to_string(), "bad number: invalid digit found in string");
}
