use life_fix::{Cue, first_speaker, summary};

fn cue(speaker: &str, text: &str) -> Cue {
    Cue {
        speaker: speaker.to_string(),
        text: text.to_string(),
    }
}

#[test]
fn first_speaker_is_borrowed() {
    let cues = [cue("Ana", "hi"), cue("Ben", "yo")];
    let who: &str = first_speaker(&cues, "?");
    assert_eq!(who, "Ana");
    let none: &str = first_speaker(&[], "nobody");
    assert_eq!(none, "nobody");
}

#[test]
fn summary_outlives_the_cues() {
    let s = {
        let cues = vec![cue("Ana", "hi"), cue("Ben", "yo")];
        summary(&cues)
    };
    assert_eq!(s.title, "2 cues by Ana");
    assert_eq!(s.cues, 2);
    assert_eq!(summary(&[]).title, "0 cues by nobody");
}
