use trait_fromstr::{Cue, CueParseError};

#[test]
fn parses() {
    let c = " 1500 Hola amigo ".parse::<Cue>();
    assert_eq!(
        c,
        Ok(Cue {
            start_ms: 1500,
            text: "Hola amigo".into()
        })
    );
}

#[test]
fn missing_text() {
    assert_eq!("1500".parse::<Cue>(), Err(CueParseError::MissingText));
    assert_eq!("1500    ".parse::<Cue>(), Err(CueParseError::MissingText));
    assert_eq!("".parse::<Cue>(), Err(CueParseError::MissingText));
}

#[test]
fn bad_start() {
    assert!(matches!(
        "x Hola".parse::<Cue>(),
        Err(CueParseError::BadStart(_))
    ));
}
