use variant::{StampError, parse_stamp};

#[test]
fn ok() {
    assert_eq!(parse_stamp("01:30"), Ok(90));
    assert_eq!(parse_stamp(" 0:05 "), Ok(5));
    assert_eq!(parse_stamp("120:00"), Ok(7_200));
}

#[test]
fn errors() {
    assert_eq!(parse_stamp("90"), Err(StampError::NoColon("90".into())));
    assert_eq!(parse_stamp("1:75"), Err(StampError::Seconds(75)));
    assert_eq!(
        parse_stamp("x:10").unwrap_err().to_string(),
        "bad number: invalid digit found in string"
    );
    assert!(matches!(parse_stamp("1:"), Err(StampError::Number(_))));
}
