use gen_fill::Timeline;

fn sample() -> Timeline<&'static str> {
    let mut t = Timeline::new();
    t.add(2_000, "adiós");
    t.add(0, "hola");
    t.add(1_000, "¿qué?");
    t
}

#[test]
fn at() {
    let t = sample();
    assert_eq!(t.at(0), Some(&"hola"));
    assert_eq!(t.at(1_500), Some(&"¿qué?"));
    assert_eq!(t.at(1_000), Some(&"¿qué?"));
    assert_eq!(t.at(99_000), Some(&"adiós"));
}

#[test]
fn before_first() {
    let mut t = Timeline::new();
    t.add(500, 7u8);
    assert_eq!(t.at(499), None);
    assert_eq!(t.at(500), Some(&7));
}

#[test]
fn render() {
    assert_eq!(sample().render(), "0: hola\n1000: ¿qué?\n2000: adiós\n");
}

#[test]
fn works_for_unprintable_items() {
    let mut t: Timeline<Vec<u8>> = Timeline::new();
    t.add(0, vec![1, 2]);
    assert_eq!(t.at(10), Some(&vec![1, 2]));
}
