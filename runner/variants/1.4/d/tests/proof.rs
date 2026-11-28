use std::time::{Duration, Instant};
use variant::speakers;

#[test]
fn first_appearance_order() {
    let lines = [
        "ANA: hola",
        "LUIS: ¿qué?",
        "sin hablante",
        "ANA: nada",
        "EVA: ya",
    ];
    assert_eq!(speakers(&lines), ["ANA", "LUIS", "EVA"]);
    assert!(speakers(&[]).is_empty());
}

#[test]
fn fast_on_100k() {
    let owned: Vec<String> = (0..100_000)
        .map(|i| format!("S{}: x", i % 50_000))
        .collect();
    let lines: Vec<&str> = owned.iter().map(String::as_str).collect();
    let start = Instant::now();
    let got = speakers(&lines);
    assert_eq!(got.len(), 50_000);
    assert_eq!(got[49_999], "S49999");
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "took {:?}",
        start.elapsed()
    );
}
