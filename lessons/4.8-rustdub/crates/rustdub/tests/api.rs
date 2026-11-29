use rustdub::{Track, convert};

const SRT: &str =
    "1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n";

#[test]
fn track_api() {
    let mut t = Track::parse(SRT).unwrap();
    assert_eq!(t.count(), 2);
    assert_eq!(t.text_at(1_500.0).as_deref(), Some("Hello"));
    assert_eq!(t.text_at(2_700.0), None);
    assert_eq!(t.text_at(-5.0), None);
    t.shift(1_000);
    assert_eq!(t.text_at(2_700.0).as_deref(), Some("Hello"));
    assert!(
        t.to_format("vtt")
            .unwrap()
            .starts_with("WEBVTT\n\n00:00:02.000 --> 00:00:03.500\nHello\n")
    );
    assert_eq!(
        t.to_format("ass").err().as_deref(),
        Some("unknown format `ass`")
    );
}

#[test]
fn errors_are_subcore_messages() {
    assert_eq!(
        Track::parse("1\nnope\nx\n").err().as_deref(),
        Some("line 2: bad timing")
    );
    assert!(convert(SRT, "vtt").unwrap().starts_with("WEBVTT"));
    assert_eq!(
        convert(SRT, "x").err().as_deref(),
        Some("unknown format `x`")
    );
}
