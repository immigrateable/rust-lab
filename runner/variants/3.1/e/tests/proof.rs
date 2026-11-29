#[test]
fn prelude() {
    use variant::prelude::*;
    assert_eq!(parse_ms("01:30"), Some(90_000));
    assert_eq!(Cue::at("00:02", "Hi").map(|c| c.ms), Some(2_000));
}

#[test]
fn paths() {
    assert_eq!(variant::time::parse_ms("x"), None);
    let c: variant::Cue = variant::Cue::at("10:00", "x").unwrap();
    assert_eq!(c.text, "x");
}
