mod common;
use common::{cue, parse_err};
use subcore::{Format, Srt};

const SRT: &str =
    "1\n00:00:01,000 --> 00:00:02,500\nHello\nthere\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n";

#[test]
fn parses_blocks() {
    assert_eq!(
        Srt.parse(SRT).unwrap(),
        [cue(1_000, 2_500, "Hello\nthere"), cue(3_000, 4_000, "Bye")]
    );
}

#[test]
fn tolerates_crlf_bom_and_extra_blank_lines() {
    let messy = format!("\u{feff}\n\n{}\n\n\n", SRT.replace('\n', "\r\n"));
    assert_eq!(Srt.parse(&messy).unwrap().len(), 2);
    assert_eq!(Srt.parse("").unwrap(), []);
    assert_eq!(
        Srt.parse("7\n01:02:03,004 --> 10:00:00,000\nx").unwrap(),
        [cue(3_723_004, 36_000_000, "x")]
    );
}

#[test]
fn writes_blocks() {
    let cues = [cue(1_000, 2_500, "Hello\nthere"), cue(3_000, 4_000, "Bye")];
    assert_eq!(Srt.write(&cues), SRT);
    assert_eq!(Srt.write(&[]), "");
    assert_eq!(Srt.parse(&Srt.write(&cues)).unwrap(), cues);
}

#[test]
fn errors_point_at_the_line() {
    let base = "1\n00:00:01,000 --> 00:00:02,000\nok\n\n";
    let cases = [
        ("x\n00:00:01,000 --> 00:00:02,000\nhi\n", 5, "bad index"),
        ("2\n00:00:01.000 --> 00:00:02,000\nhi\n", 6, "bad timing"),
        ("2\n00:00:03,000 --> 00:00:02,000\nhi\n", 6, "bad timing"),
        ("2\n00:60:01,000 --> 00:61:02,000\nhi\n", 6, "bad timing"),
        ("2\n0:00:01,000 --> 00:00:02,000\nhi\n", 6, "bad timing"),
        ("2\n00:00:01,00 --> 00:00:02,000\nhi\n", 6, "bad timing"),
        ("2\n00:00:01,000 -> 00:00:02,000\nhi\n", 6, "bad timing"),
        ("2\n", 6, "no timing"),
        ("2\n00:00:01,000 --> 00:00:02,000\n", 7, "no text"),
    ];
    for (tail, line, msg) in cases {
        let input = format!("{base}{tail}");
        assert_eq!(Srt.parse(&input), Err(parse_err(line, msg)), "{input:?}");
    }
}

#[test]
fn error_message() {
    assert_eq!(Srt.parse("x").unwrap_err().to_string(), "line 1: bad index");
}
