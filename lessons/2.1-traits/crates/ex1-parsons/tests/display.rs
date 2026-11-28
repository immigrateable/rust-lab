use trait_parsons::Cue;

#[test]
fn displays() {
    let c = Cue {
        start_ms: 1500,
        text: "Hola".into(),
    };
    assert_eq!(format!("{c}"), "[1.500] Hola");
    let c = Cue {
        start_ms: 62_007,
        text: "¿Qué?".into(),
    };
    assert_eq!(c.to_string(), "[62.007] ¿Qué?");
}
