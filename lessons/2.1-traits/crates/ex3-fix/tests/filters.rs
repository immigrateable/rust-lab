use trait_dyn::{Filter, apply, default_filters};

const LINES: [&str; 4] = [
    "Hola",
    "[música]",
    "Esta línea es demasiado larga para caber en la pantalla",
    "Adiós",
];

#[test]
fn defaults() {
    let filters: Vec<Box<dyn Filter>> = default_filters();
    assert_eq!(apply(&filters, &LINES), ["Hola", "Adiós"]);
}

struct NoHola;

impl Filter for NoHola {
    fn keep(&self, line: &str) -> bool {
        line != "Hola"
    }
}

#[test]
fn add_your_own() {
    let mut filters = default_filters();
    filters.push(Box::new(NoHola));
    assert_eq!(apply(&filters, &LINES), ["Adiós"]);
}
