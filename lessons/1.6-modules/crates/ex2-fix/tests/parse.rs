use mod_visibility::parse::parse_line;

#[test]
fn parses_through_public_api() {
    let c = parse_line("1500  Hola ").expect("valid");
    assert_eq!((c.start_ms(), c.text()), (1500, "Hola"));
    assert!(parse_line("soon Hola").is_none());
}
