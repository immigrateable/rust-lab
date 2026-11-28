use gen_mixed::{Cue, Scored, Take, best};

fn cue(start_ms: u32, end_ms: u32, text: &str) -> Cue {
    Cue {
        start_ms,
        end_ms,
        text: text.into(),
    }
}

#[test]
fn cue_score() {
    assert_eq!(cue(0, 2_000, "buenas noches").score(), 6);
    assert_eq!(cue(1_000, 1_500, "¡sí!").score(), 8);
    assert_eq!(cue(5_000, 5_000, "x").score(), 0);
}

#[test]
fn best_cue() {
    let cues = [
        cue(0, 1_000, "hola"),
        cue(0, 1_000, "adiós amigo"),
        cue(0, 1_000, "qué tal hoy"),
    ];
    assert_eq!(best(&cues).map(|c| c.text.as_str()), Some("adiós amigo"));
}

#[test]
fn best_take() {
    let takes = [
        Take {
            actor: "Ana".into(),
            rating: 7,
        },
        Take {
            actor: "Luis".into(),
            rating: 9,
        },
        Take {
            actor: "Eva".into(),
            rating: 9,
        },
    ];
    assert_eq!(best(&takes).map(|t| t.actor.as_str()), Some("Luis"));
    assert!(best::<Take>(&[]).is_none());
}
