use clap::error::ErrorKind;
use cli_fill::{Format, parse};

#[test]
fn defaults() {
    let a = parse(&["convert", "a.srt"]).unwrap();
    assert_eq!(a.input, "a.srt");
    assert_eq!(a.to, Format::Vtt);
    assert_eq!(a.output, None);
    assert!(!a.verbose);
}

#[test]
fn everything_given() {
    let a = parse(&["convert", "-t", "srt", "--output", "b.srt", "-v", "a.vtt"]).unwrap();
    assert_eq!(
        (a.to, a.output.as_deref(), a.verbose),
        (Format::Srt, Some("b.srt"), true)
    );
    assert!(
        parse(&["convert", "a", "--verbose", "--to", "vtt"])
            .unwrap()
            .verbose
    );
}

#[test]
fn errors() {
    assert_eq!(
        parse(&["convert", "a", "--to", "ass"]).unwrap_err().kind(),
        ErrorKind::InvalidValue
    );
    assert_eq!(
        parse(&["convert"]).unwrap_err().kind(),
        ErrorKind::MissingRequiredArgument
    );
    assert_eq!(
        parse(&["convert", "--version"]).unwrap_err().kind(),
        ErrorKind::DisplayVersion
    );
}
