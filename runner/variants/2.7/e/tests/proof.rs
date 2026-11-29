use variant::{Cue, from_json, to_json};

fn cue(start_ms: u64, end_ms: u64, text: &str) -> Cue {
    Cue {
        start_ms,
        end_ms,
        text: text.into(),
    }
}

#[test]
fn writes_srt_times() {
    assert_eq!(
        to_json(&[cue(1_000, 3_725_004, "Hi")]),
        r#"[{"start":"00:00:01,000","end":"01:02:05,004","text":"Hi"}]"#
    );
}

#[test]
fn reads_srt_times() {
    assert_eq!(
        from_json(r#"[{"text":"Hi","start":"00:01:02,500","end":"10:00:00,000"}]"#).unwrap(),
        [cue(62_500, 36_000_000, "Hi")]
    );
}

#[test]
fn round_trip() {
    let cues = vec![cue(0, 999, "a"), cue(59_999, 60_000, "b")];
    assert_eq!(from_json(&to_json(&cues)).unwrap(), cues);
}

#[test]
fn malformed_times_are_errors() {
    for bad in [
        "1000",
        "00:00:01.000",
        "0:00:01,000",
        "00:00:01,0",
        "aa:00:01,000",
        "00:00:00:01,000",
    ] {
        let json = format!(r#"[{{"start":"{bad}","end":"00:00:02,000","text":"x"}}]"#);
        assert!(from_json(&json).is_err(), "{bad}");
    }
    assert!(from_json(r#"[{"start":1000,"end":"00:00:02,000","text":"x"}]"#).is_err());
}
