use variant::{parse, parse_duration};

#[test]
fn durations() {
    assert_eq!(parse_duration("500ms"), Ok(500));
    assert_eq!(parse_duration("1.5s"), Ok(1_500));
    assert_eq!(parse_duration("2m"), Ok(120_000));
    assert_eq!(parse_duration("0.0004s"), Ok(0));
    assert_eq!(parse_duration("0.0006s"), Ok(1));
    for bad in ["", "500", "ms", "1.5h", "x s", "-1s", "1.5 s"] {
        assert!(parse_duration(bad).is_err(), "{bad}");
    }
}

#[test]
fn as_value_parser() {
    let a = parse(&["p", "--delay", "1.5s"]).unwrap();
    assert_eq!((a.delay, a.gap), (1_500, 0));
    assert_eq!(
        parse(&["p", "--delay", "1m", "--gap", "250ms"])
            .unwrap()
            .gap,
        250
    );
    assert!(parse(&["p", "--delay", "soon"]).is_err());
    assert!(parse(&["p"]).is_err());
}
