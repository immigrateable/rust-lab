use variant::{Cue, text_or, who_said};

fn cue(speaker: &str, text: &str) -> Cue {
    Cue {
        speaker: speaker.to_string(),
        text: text.to_string(),
    }
}

fn cues() -> Vec<Cue> {
    vec![cue("Ana", "hi"), cue("Ben", "yo there"), cue("Ben", "bye")]
}

#[test]
fn text_or_keeps_only_cues_and_fallback() {
    let cues = cues();
    let t: &str = {
        let who = String::from("Ben");
        text_or(&cues, &who, "-")
    };
    assert_eq!(t, "yo there");
    let f: &str = {
        let who = String::from("Zed");
        text_or(&cues, &who, "-")
    };
    assert_eq!(f, "-");
}

#[test]
fn who_said_keeps_only_cues() {
    let cues = cues();
    let s: Option<&str> = {
        let word = String::from("bye");
        who_said(&cues, &word)
    };
    assert_eq!(s, Some("Ben"));
    assert_eq!(who_said(&cues, "h"), Some("Ana"));
    assert_eq!(who_said(&cues, "zz"), None);
}
