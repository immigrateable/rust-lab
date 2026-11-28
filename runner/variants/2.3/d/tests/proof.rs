use variant::{Cue, Rules};

fn cue(start_ms: u64, end_ms: u64, text: &str) -> Cue {
    Cue {
        start_ms,
        end_ms,
        text: text.into(),
    }
}

fn rules() -> Rules {
    let mut r = Rules::new();
    r.add(|c| (c.end_ms <= c.start_ms).then(|| String::from("no duration")));
    let max = 10;
    r.add(move |c| (c.text.chars().count() > max).then(|| format!("over {max} chars")));
    r.add(|c| c.text.trim().is_empty().then(|| String::from("empty")));
    r
}

#[test]
fn collects_in_order() {
    let r = rules();
    assert_eq!(r.check(&cue(0, 1_000, "hola")), Vec::<String>::new());
    assert_eq!(r.check(&cue(500, 500, "  ")), ["no duration", "empty"]);
    assert_eq!(
        r.check(&cue(9, 0, "demasiado largo")),
        ["no duration", "over 10 chars"]
    );
}

#[test]
fn no_rules() {
    assert!(Rules::new().check(&cue(5, 0, "")).is_empty());
}
