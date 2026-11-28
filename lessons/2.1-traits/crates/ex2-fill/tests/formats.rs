use trait_fill::{Cue, Format, Plain, Vtt};

fn cues() -> Vec<Cue> {
    vec![
        Cue {
            start_ms: 1_000,
            end_ms: 2_500,
            text: "Hola".into(),
        },
        Cue {
            start_ms: 61_000,
            end_ms: 62_000,
            text: "Adiós".into(),
        },
    ]
}

#[test]
fn plain_uses_defaults() {
    assert_eq!(Plain.header(), "");
    assert_eq!(Plain.file(&cues()), "Hola\n\nAdiós\n\n");
}

#[test]
fn vtt_overrides_header() {
    assert_eq!(
        Vtt.file(&cues()),
        "WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nHola\n\n00:01:01.000 --> 00:01:02.000\nAdiós\n\n"
    );
}

#[test]
fn empty_file_is_just_the_header() {
    assert_eq!(Vtt.file(&[]), "WEBVTT\n\n");
    assert_eq!(Plain.file(&[]), "");
}
