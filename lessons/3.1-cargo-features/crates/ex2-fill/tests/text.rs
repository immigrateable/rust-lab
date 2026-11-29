use feat_fill::{Cue, features, to_text};

#[test]
fn text_in_every_build() {
    let cues = [
        Cue {
            ms: 1,
            text: "a".into(),
        },
        Cue {
            ms: 20,
            text: "b c".into(),
        },
    ];
    assert_eq!(to_text(&cues), "1 a\n20 b c\n");
    assert_eq!(to_text(&[]), "");
}

#[test]
fn features_report_the_build() {
    let want: &[&str] = if cfg!(feature = "json") {
        &["json"]
    } else {
        &[]
    };
    assert_eq!(features(), want);
}
