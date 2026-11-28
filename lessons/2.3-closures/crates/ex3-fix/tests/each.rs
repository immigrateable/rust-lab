use clo_fnmut::{Cue, each_cue, speakers, total_chars};

fn cue(start_ms: u64, speaker: &str, text: &str) -> Cue {
    Cue {
        start_ms,
        speaker: speaker.into(),
        text: text.into(),
    }
}

fn sample() -> Vec<Cue> {
    vec![
        cue(2_000, "Luis", "¿qué?"),
        cue(0, "Ana", "hola"),
        cue(1_000, "Luis", "adiós"),
        cue(3_000, "Ana", "sí"),
    ]
}

#[test]
fn totals() {
    assert_eq!(total_chars(&sample()), 16);
    assert_eq!(total_chars(&[]), 0);
}

#[test]
fn speakers_in_start_order() {
    assert_eq!(speakers(&sample()), ["Ana", "Luis"]);
}

#[test]
fn visits_in_start_order() {
    let mut order = Vec::new();
    each_cue(&sample(), |c| order.push(c.start_ms));
    assert_eq!(order, [0, 1_000, 2_000, 3_000]);
}
