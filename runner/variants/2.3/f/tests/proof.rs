use variant::{repeat, then};

#[test]
fn then_chains_types() {
    let to_secs = then(|ms: u64| ms + 500, |ms| ms / 1000);
    assert_eq!(to_secs(2_600), 3);
    let label = then(|s: &str| s.trim().to_string(), |s| format!("[{s}]"));
    assert_eq!(label("  hola "), "[hola]");
    let len_then_double = then(|s: String| s.chars().count(), |n| n * 2);
    assert_eq!(len_then_double(String::from("adiós")), 10);
}

#[test]
fn repeats() {
    let add_100 = |x| x + 100;
    assert_eq!(repeat(add_100, 3)(5), 305);
    assert_eq!(repeat(add_100, 0)(5), 5);
    assert_eq!(repeat(|x| x * 2, 10)(1), 1_024);
}
