use err_thiserror::{CueError, parse_timing};

#[test]
fn parses() {
    assert_eq!(parse_timing("1000 --> 2500", 1), Ok((1000, 2500)));
}

#[test]
fn missing_arrow_message() {
    let e = parse_timing("1000 2500", 3).unwrap_err();
    assert_eq!(e, CueError::MissingArrow { line: 3 });
    assert_eq!(e.to_string(), "line 3: missing \"-->\"");
}

#[test]
fn bad_end_time() {
    let e = parse_timing("10 --> 2x", 7).unwrap_err();
    assert_eq!(e.to_string(), "line 7: bad time \"2x\"");
}
