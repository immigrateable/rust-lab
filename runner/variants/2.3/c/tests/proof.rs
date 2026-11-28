use variant::{Cue, by_speaker, longest_first};

fn cue(start_ms: u64, speaker: &str, text: &str) -> Cue {
    Cue {
        start_ms,
        speaker: speaker.into(),
        text: text.into(),
    }
}

fn starts(cues: &[Cue]) -> Vec<u64> {
    cues.iter().map(|c| c.start_ms).collect()
}

#[test]
fn speaker_then_start() {
    let mut v = vec![
        cue(300, "Luis", "a"),
        cue(200, "Ana", "b"),
        cue(100, "Luis", "c"),
        cue(400, "Ana", "d"),
    ];
    by_speaker(&mut v);
    assert_eq!(starts(&v), [200, 400, 100, 300]);
}

#[test]
fn longest_first_is_stable() {
    let mut v = vec![
        cue(0, "A", "sí"),
        cue(1, "A", "adiós"),
        cue(2, "A", "no"),
        cue(3, "A", "¿qué?"),
        cue(4, "A", "hola"),
    ];
    longest_first(&mut v);
    assert_eq!(starts(&v), [1, 3, 4, 0, 2]);
}
