use feat_mixed::{Cue, exporter, exporters};

fn cues() -> Vec<Cue> {
    vec![
        Cue {
            ms: 5,
            text: "Hi".into(),
        },
        Cue {
            ms: 9,
            text: "Bye".into(),
        },
    ]
}

#[test]
fn exporters_match_the_build() {
    let mut want = vec!["text"];
    if cfg!(feature = "srt") {
        want.push("srt");
    }
    if cfg!(feature = "json") {
        want.push("json");
    }
    let names: Vec<&str> = exporters().iter().map(|e| e.name()).collect();
    assert_eq!(names, want);
}

#[test]
fn text_and_unknown() {
    assert_eq!(exporter("text").unwrap().export(&cues()), "5 Hi\n9 Bye\n");
    assert!(exporter("xml").is_none());
    assert_eq!(exporter("json").is_some(), cfg!(feature = "json"));
}

#[cfg(feature = "srt")]
#[test]
fn srt() {
    assert_eq!(exporter("srt").unwrap().export(&cues()), "1: Hi\n2: Bye\n");
}

#[cfg(feature = "json")]
#[test]
fn json() {
    assert_eq!(
        exporter("json").unwrap().export(&cues()),
        r#"[{"ms":5,"text":"Hi"},{"ms":9,"text":"Bye"}]"#
    );
    assert_eq!(exporter("json").unwrap().export(&[]), "[]");
}
