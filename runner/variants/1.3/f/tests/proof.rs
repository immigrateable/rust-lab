use variant::{Color, parse_color};

#[test]
fn parses() {
    assert_eq!(
        parse_color("#ff8800"),
        Some(Color {
            r: 255,
            g: 136,
            b: 0
        })
    );
    assert_eq!(
        parse_color(" #00Aa0F "),
        Some(Color {
            r: 0,
            g: 170,
            b: 15
        })
    );
}

#[test]
fn rejects() {
    assert_eq!(parse_color("ff8800"), None);
    assert_eq!(parse_color("#ff880"), None);
    assert_eq!(parse_color("#ff88000"), None);
    assert_eq!(parse_color("#gg8800"), None);
    assert_eq!(parse_color("#+f8800"), None);
    assert_eq!(parse_color("#ñf880"), None);
    assert_eq!(parse_color(""), None);
}
