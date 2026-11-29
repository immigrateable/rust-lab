use clap::error::ErrorKind;
use variant::{Format, parse};

#[test]
fn names_and_alias() {
    assert_eq!(
        parse(&["p", "--format", "srt"]).unwrap().format,
        Format::Srt
    );
    assert_eq!(
        parse(&["p", "--format", "vtt"]).unwrap().format,
        Format::Vtt
    );
    assert_eq!(
        parse(&["p", "--format", "webvtt"]).unwrap().format,
        Format::Vtt
    );
    let a = parse(&["p", "--format", "json", "--fallback", "srt"]).unwrap();
    assert_eq!((a.format, a.fallback), (Format::Json, Some(Format::Srt)));
    assert_eq!(parse(&["p", "--format", "srt"]).unwrap().fallback, None);
}

#[test]
fn bad_values() {
    assert_eq!(
        parse(&["p", "--format", "ass"]).err().map(|e| e.kind()),
        Some(ErrorKind::InvalidValue)
    );
    assert_eq!(
        parse(&["p"]).err().map(|e| e.kind()),
        Some(ErrorKind::MissingRequiredArgument)
    );
}
