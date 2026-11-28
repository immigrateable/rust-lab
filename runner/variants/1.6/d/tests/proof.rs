use variant::{Cue, render};

#[test]
fn flat_api() {
    let cues = [
        Cue {
            start_ms: 0,
            text: "hola".into(),
        },
        Cue {
            start_ms: 900,
            text: "sí".into(),
        },
    ];
    assert_eq!(render(&cues), "0 hola\n900 sí\n");
}
