use variant::{Format, detect};

#[test]
fn detects() {
    assert_eq!(detect("WEBVTT\n"), Format::Vtt);
    assert_eq!(detect("\u{feff}WEBVTT"), Format::Vtt);
    assert_eq!(detect("1\n00:00"), Format::Srt);
}
