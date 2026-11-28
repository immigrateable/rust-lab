use variant::parse_ranges;

#[test]
fn parses_ranges() {
    assert_eq!(
        parse_ranges("0-1000\n\n  1500-2500 \n"),
        Ok(vec![(0, 1_000), (1_500, 2_500)])
    );
    assert_eq!(parse_ranges(""), Ok(vec![]));
}

#[test]
fn first_bad_line_counts_blanks() {
    assert_eq!(
        parse_ranges("0-10\n\nabc\n5"),
        Err("line 3: abc".to_string())
    );
    assert_eq!(parse_ranges(" 7 \n1-x"), Err("line 1: 7".to_string()));
    assert_eq!(parse_ranges("1-2\n3-4-5"), Err("line 2: 3-4-5".to_string()));
}
