use tpack_parsons::parse;

#[test]
fn parses() {
    assert_eq!(parse("1.10.2"), Some((1, 10, 2)));
    assert!(parse("1.10.0") > parse("1.9.3"));
    for bad in ["1.2", "1.2.3.4", "1.a.3", "", "1..3", "v1.2.3"] {
        assert_eq!(parse(bad), None, "{bad}");
    }
}
