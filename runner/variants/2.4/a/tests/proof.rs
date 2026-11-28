use variant::{Cue, numbered, word_count};

fn cues(texts: &[&str]) -> Vec<Cue> {
    texts
        .iter()
        .map(|t| Cue {
            text: t.to_string(),
        })
        .collect()
}

#[test]
fn numbers_kept_lines() {
    let c = cues(&[" hola ", "  ", "¿qué tal?", "", "adiós"]);
    assert_eq!(numbered(&c), "1. hola\n2. ¿qué tal?\n3. adiós");
    assert_eq!(numbered(&cues(&["  "])), "");
    assert_eq!(numbered(&[]), "");
}

#[test]
fn counts_words() {
    assert_eq!(word_count(&cues(&["hola  Ana", " ", "sí sí sí"])), 5);
    assert_eq!(word_count(&[]), 0);
}
