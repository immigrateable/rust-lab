use clo_mixed::{Cue, by_second, by_speaker, group_by};

fn cue(start_ms: u64, speaker: &str, text: &str) -> Cue {
    Cue {
        start_ms,
        speaker: speaker.into(),
        text: text.into(),
    }
}

fn texts(cues: &[Cue]) -> Vec<&str> {
    cues.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn groups_words_by_length() {
    let g = group_by(vec!["sí", "hola", "no", "casa"], |w| w.chars().count());
    assert_eq!(g.keys().copied().collect::<Vec<_>>(), [2, 4]);
    assert_eq!(g[&2], ["sí", "no"]);
    assert_eq!(g[&4], ["hola", "casa"]);
    assert!(group_by(Vec::<u8>::new(), |x| *x).is_empty());
}

#[test]
fn seconds() {
    let g = by_second(vec![
        cue(1_500, "Ana", "b"),
        cue(200, "Luis", "a"),
        cue(1_999, "Ana", "c"),
    ]);
    assert_eq!(g.keys().copied().collect::<Vec<_>>(), [0, 1]);
    assert_eq!(texts(&g[&1]), ["b", "c"]);
}

#[test]
fn speakers() {
    let g = by_speaker(vec![
        cue(0, "Luis", "uno"),
        cue(1, "Ana", "dos"),
        cue(2, "Luis", "tres"),
    ]);
    assert_eq!(
        g.keys().map(String::as_str).collect::<Vec<_>>(),
        ["Ana", "Luis"]
    );
    assert_eq!(texts(&g["Luis"]), ["uno", "tres"]);
}
