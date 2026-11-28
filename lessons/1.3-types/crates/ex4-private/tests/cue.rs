use types_cue::Cue;

#[test]
fn valid_cue() {
    let c = Cue::new(1000, 2500, "Hola".to_string()).expect("valid range");
    assert_eq!((c.start_ms(), c.end_ms(), c.text()), (1000, 2500, "Hola"));
    assert_eq!(c.duration_ms(), 1500);
}

#[test]
fn rejects_backwards_and_empty_ranges() {
    assert_eq!(Cue::new(9, 1, String::new()), None);
    assert_eq!(Cue::new(5, 5, String::new()), None);
}
