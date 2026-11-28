use variant::Line;

fn line(speaker: &str, text: &str) -> Line {
    Line {
        speaker: speaker.into(),
        text: text.into(),
    }
}

#[test]
fn equal_ignoring_case_spaces_speaker() {
    assert_eq!(line("ANA", " ¡HOLA! "), line("LUIS", "¡hola!"));
    assert_eq!(line("ANA", "Él dijo"), line("ANA", "él dijo"));
}

#[test]
fn different_text() {
    assert_ne!(line("ANA", "hola"), line("ANA", "hola amigo"));
    assert_ne!(line("ANA", "ho la"), line("ANA", "hola"));
}
