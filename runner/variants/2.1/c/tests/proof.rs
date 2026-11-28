use variant::{Clip, Silence, Speech, total_ms};

#[test]
fn lengths() {
    assert_eq!(Silence(450).len_ms(), 450);
    assert_eq!(
        Speech {
            text: " buenas  noches ".into()
        }
        .len_ms(),
        600
    );
}

#[test]
fn mixed_total() {
    let clips: Vec<Box<dyn Clip>> = vec![
        Box::new(Speech {
            text: "hola".into(),
        }),
        Box::new(Silence(1_000)),
        Box::new(Speech {
            text: "¿qué tal?".into(),
        }),
    ];
    assert_eq!(total_ms(&clips), 1_900);
    assert_eq!(total_ms(&[]), 0);
}
