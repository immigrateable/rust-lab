use iter_parsons::{Cue, speaker_lines};

fn cue(speaker: &str, text: &str) -> Cue {
    Cue {
        speaker: speaker.into(),
        text: text.into(),
    }
}

#[test]
fn one_speaker_trimmed_in_order() {
    let cues = [
        cue("Ana", " hola "),
        cue("Luis", "¿qué?"),
        cue("Ana", "   "),
        cue("Ana", "adiós"),
    ];
    assert_eq!(speaker_lines(&cues, "Ana"), ["hola", "adiós"]);
    assert_eq!(speaker_lines(&cues, "Luis"), ["¿qué?"]);
    assert!(speaker_lines(&cues, "Eva").is_empty());
}
