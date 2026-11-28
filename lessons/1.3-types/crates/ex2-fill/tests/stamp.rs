use types_let_else::{Stamp, parse_mm_ss};

#[test]
fn valid() {
    assert_eq!(parse_mm_ss("01:30"), Stamp::Seconds(90));
    assert_eq!(parse_mm_ss("0:59"), Stamp::Seconds(59));
}

#[test]
fn missing_colon() {
    assert_eq!(parse_mm_ss("130"), Stamp::Invalid("missing ':'"));
}

#[test]
fn not_numbers() {
    assert_eq!(parse_mm_ss("ab:10"), Stamp::Invalid("not a number"));
}

#[test]
fn seconds_out_of_range() {
    assert_eq!(
        parse_mm_ss("1:60"),
        Stamp::Invalid("seconds must be below 60")
    );
}
