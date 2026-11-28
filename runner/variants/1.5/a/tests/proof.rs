use variant::{VolumeError, parse_volume};

#[test]
fn ok() {
    assert_eq!(parse_volume(" 80 "), Ok(80));
    assert_eq!(parse_volume("100"), Ok(100));
}

#[test]
fn errors() {
    assert_eq!(parse_volume("101"), Err(VolumeError::TooLoud(101)));
    assert_eq!(parse_volume("5000"), Err(VolumeError::TooLoud(5000)));
    assert_eq!(
        parse_volume("loud").unwrap_err().to_string(),
        "not a number: invalid digit found in string"
    );
}
