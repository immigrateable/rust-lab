testkit::install_counting_allocator!();

use variant::{summary, total_bytes};

fn cues() -> Vec<String> {
    vec!["Hola".to_string(), "¿qué?".to_string()]
}

#[test]
fn summary_works() {
    assert_eq!(summary(cues()), (11, "Hola|¿qué?".to_string()));
}

#[test]
fn total_borrows() {
    let c = cues();
    assert_eq!(total_bytes(&c), 11);
    assert_eq!(c.len(), 2);
}

#[test]
fn one_allocation() {
    let c = cues();
    let (_, allocs) = testkit::count_allocs(|| summary(c));
    assert_eq!(allocs, 1);
}
