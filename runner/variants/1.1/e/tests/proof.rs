testkit::install_counting_allocator!();

use variant::loud_lines;

fn lines() -> Vec<String> {
    vec![
        "¡NO PUEDE SER!".to_string(),
        "Hola Ana".to_string(),
        "ÉSO".to_string(),
    ]
}

#[test]
fn counts() {
    assert_eq!(loud_lines(&lines()), 2);
    assert_eq!(loud_lines(&[]), 0);
}

#[test]
fn copies_nothing() {
    let l = lines();
    let (n, allocs) = testkit::count_allocs(|| loud_lines(&l));
    assert_eq!(n, 2);
    assert_eq!(allocs, 0);
}
