use iter_mixed::{Cue, top_words, vocabulary, words};

fn cues(texts: &[&str]) -> Vec<Cue> {
    texts
        .iter()
        .map(|t| Cue {
            text: t.to_string(),
        })
        .collect()
}

#[test]
fn splits_trims_lowercases() {
    assert_eq!(
        words("¡Hola, Ana!  ¿Qué tal? — bien").collect::<Vec<_>>(),
        ["hola", "ana", "qué", "tal", "bien"]
    );
    assert_eq!(words("   ").count(), 0);
}

#[test]
fn top_words_by_count_then_name() {
    let c = cues(&["Sí, sí.", "No sé... sí", "no, NO", "vale"]);
    assert_eq!(
        top_words(&c, 3),
        [
            ("no".to_string(), 3),
            ("sí".to_string(), 3),
            ("sé".to_string(), 1)
        ]
    );
    assert_eq!(top_words(&c, 100).len(), 4);
    assert!(top_words(&c, 0).is_empty());
    assert!(top_words(&[], 3).is_empty());
}

#[test]
fn counts_distinct_words() {
    assert_eq!(vocabulary(&cues(&["Hola hola", "HOLA, Ana"])), 2);
    assert_eq!(vocabulary(&[]), 0);
}
