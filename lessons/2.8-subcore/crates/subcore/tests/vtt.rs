mod common;
use common::{cue, parse_err};
use subcore::{Format, Vtt};

const VTT: &str =
    "WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nHello\nthere\n\n00:00:03.000 --> 00:00:04.000\nBye\n";

#[test]
fn parses_cues() {
    assert_eq!(
        Vtt.parse(VTT).unwrap(),
        [cue(1_000, 2_500, "Hello\nthere"), cue(3_000, 4_000, "Bye")]
    );
}

#[test]
fn identifiers_settings_short_times_and_notes() {
    let input = "\u{feff}WEBVTT - Film\nKind: captions\n\nNOTE written by Ana\nover two lines\n\nSTYLE\n::cue { color: red }\n\nintro\n01:02.500 --> 01:03.000 align:start line:0\nHi\n\n2\n01:00:00.000 --> 01:00:01.000\nBye\n";
    assert_eq!(
        Vtt.parse(input).unwrap(),
        [cue(62_500, 63_000, "Hi"), cue(3_600_000, 3_601_000, "Bye")]
    );
}

#[test]
fn writes_cues() {
    let cues = [cue(1_000, 2_500, "Hello\nthere"), cue(3_000, 4_000, "Bye")];
    assert_eq!(Vtt.write(&cues), VTT);
    assert_eq!(Vtt.write(&[]), "WEBVTT\n");
    assert_eq!(Vtt.parse(&Vtt.write(&cues)).unwrap(), cues);
}

#[test]
fn errors() {
    assert_eq!(
        Vtt.parse("1\n00:00:01.000 --> 00:00:02.000\nhi\n"),
        Err(parse_err(1, "missing WEBVTT header"))
    );
    assert_eq!(Vtt.parse(""), Err(parse_err(1, "missing WEBVTT header")));
    assert_eq!(
        Vtt.parse("\nWEBVTT\n"),
        Err(parse_err(1, "missing WEBVTT header"))
    );
    assert_eq!(
        Vtt.parse("WEBVTT\n\n00:00:01,000 --> 00:00:02.000\nhi\n"),
        Err(parse_err(3, "bad timing"))
    );
    assert_eq!(
        Vtt.parse("WEBVTT\n\nid\n00:00:01.000 --> 00:00:02.000\n"),
        Err(parse_err(5, "no text"))
    );
    assert_eq!(
        Vtt.parse("WEBVTT\n\nid only\n"),
        Err(parse_err(4, "no timing"))
    );
}
