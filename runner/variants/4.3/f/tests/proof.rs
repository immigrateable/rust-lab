use variant::{Settings, parse_settings};

#[test]
fn parses() {
    assert_eq!(parse_settings(""), Settings { size: 24, on: true });
    assert_eq!(
        parse_settings("size=30;on=false"),
        Settings {
            size: 30,
            on: false
        }
    );
    assert_eq!(
        parse_settings(" on = false ; size = x ; color=red"),
        Settings {
            size: 24,
            on: false
        }
    );
}
