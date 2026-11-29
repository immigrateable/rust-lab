use variant::{Cue, Format, all, format_for};

fn cues() -> Vec<Cue> {
    vec![
        Cue {
            start_ms: 1_000,
            end_ms: 2_500,
            text: "Hi".to_string(),
        },
        Cue {
            start_ms: 61_000,
            end_ms: 3_725_004,
            text: "Bye".to_string(),
        },
    ]
}

#[test]
fn srt_by_name() {
    let f: Box<dyn Format> = format_for("srt").unwrap();
    assert_eq!(f.name(), "srt");
    assert_eq!(
        f.render(&cues()),
        "1\n00:00:01,000 --> 00:00:02,500\nHi\n\n2\n00:01:01,000 --> 01:02:05,004\nBye\n"
    );
}

#[test]
fn plain_by_name() {
    assert_eq!(format_for("plain").unwrap().render(&cues()), "Hi\nBye\n");
    assert_eq!(format_for("plain").unwrap().render(&[]), "");
}

#[test]
fn unknown_and_all() {
    assert!(format_for("vtt").is_none());
    let names: Vec<String> = all().iter().map(|f| f.name().to_string()).collect();
    assert_eq!(names, ["srt", "plain"]);
}
