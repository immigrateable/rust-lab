use variant::numberer;

#[test]
fn counts_up() {
    let mut num = numberer(1);
    assert_eq!(num("hola"), "1. hola");
    assert_eq!(num("adiós"), "2. adiós");
    assert_eq!(num("¿qué?"), "3. ¿qué?");
}

#[test]
fn separate_counters() {
    let mut a = numberer(10);
    let mut b = numberer(1);
    assert_eq!(a("x"), "10. x");
    assert_eq!(b("y"), "1. y");
    assert_eq!(a("z"), "11. z");
    assert_eq!(b("w"), "2. w");
}

#[test]
fn with_map() {
    let lines: Vec<String> = ["sí", "no"].into_iter().map(numberer(5)).collect();
    assert_eq!(lines, ["5. sí", "6. no"]);
}
