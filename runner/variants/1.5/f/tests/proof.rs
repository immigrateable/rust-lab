use std::error::Error;
use variant::{RateError, parse_rate};

#[test]
fn parses() {
    assert_eq!(parse_rate(" 24 "), Ok(24));
    assert_eq!(parse_rate(""), Err(RateError::Empty));
    assert_eq!(parse_rate("0"), Err(RateError::Zero));
}

#[test]
fn display() {
    assert_eq!(RateError::Empty.to_string(), "empty rate");
    assert_eq!(RateError::Zero.to_string(), "rate must not be 0");
    assert_eq!(
        parse_rate("x").unwrap_err().to_string(),
        "bad rate: invalid digit found in string"
    );
}

#[test]
fn is_an_error_with_source() {
    let e: Box<dyn Error> = Box::new(parse_rate("-1").unwrap_err());
    assert_eq!(
        e.source().map(|s| s.to_string()).as_deref(),
        Some("invalid digit found in string")
    );
    assert!(RateError::Zero.source().is_none());
}
