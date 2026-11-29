mod common;
use common::cue;
use subcore::{Error, at, convert, detect, format_for, shift};

#[test]
fn format_by_name() {
    assert_eq!(format_for("srt").unwrap().name(), "srt");
    assert_eq!(format_for("VTT").unwrap().name(), "vtt");
    assert_eq!(
        format_for("ass").err(),
        Some(Error::UnknownFormat("ass".into()))
    );
}

#[test]
fn detects() {
    assert_eq!(detect("WEBVTT\n").name(), "vtt");
    assert_eq!(detect("\u{feff}WEBVTT\n").name(), "vtt");
    assert_eq!(
        detect("1\n00:00:01,000 --> 00:00:02,000\nhi\n").name(),
        "srt"
    );
}

#[test]
fn converts_both_ways() {
    let srt = "1\n00:00:01,000 --> 00:00:02,500\nHi\n";
    let vtt = "WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nHi\n";
    assert_eq!(convert(srt, "vtt").unwrap(), vtt);
    assert_eq!(convert(vtt, "srt").unwrap(), srt);
    assert_eq!(convert(srt, "srt").unwrap(), srt);
    assert!(matches!(
        convert("x", "vtt"),
        Err(Error::Parse { line: 1, .. })
    ));
    assert_eq!(
        convert(srt, "txt").err(),
        Some(Error::UnknownFormat("txt".into()))
    );
}

#[test]
fn shifts_and_clamps() {
    let mut cues = vec![cue(1_000, 2_000, "a"), cue(5_000, 6_000, "b")];
    shift(&mut cues, 500);
    assert_eq!(cues, [cue(1_500, 2_500, "a"), cue(5_500, 6_500, "b")]);
    shift(&mut cues, -2_000);
    assert_eq!(cues, [cue(0, 500, "a"), cue(3_500, 4_500, "b")]);
    shift(&mut cues[1..], -10_000);
    assert_eq!(cues[1], cue(0, 0, "b"));
}

#[test]
fn cue_at_a_moment() {
    let cues = vec![
        cue(0, 1_000, "a"),
        cue(1_000, 2_000, "b"),
        cue(3_000, 4_000, "c"),
    ];
    assert_eq!(at(&cues, 0).map(|c| c.text.as_str()), Some("a"));
    assert_eq!(at(&cues, 1_000).map(|c| c.text.as_str()), Some("b"));
    assert!(at(&cues, 2_500).is_none());
    assert!(at(&cues, 4_000).is_none());
    let found = {
        let probe = 3_500;
        at(&cues, probe)
    };
    assert_eq!(found, Some(&cues[2]));
}
