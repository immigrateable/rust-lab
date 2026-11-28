testkit::install_counting_allocator!();

use variant::longest_speaker;

fn lines() -> Vec<String> {
    vec![
        "ANA: hola".to_string(),
        "PEDRO: ¿qué?".to_string(),
        "LUZ: nada".to_string(),
    ]
}

#[test]
fn finds_longest() {
    assert_eq!(longest_speaker(&lines()), "PEDRO");
    assert_eq!(longest_speaker(&[]), "");
}

#[test]
fn borrows() {
    let l = lines();
    let (name, allocs) = testkit::count_allocs(|| longest_speaker(&l));
    assert_eq!(name, "PEDRO");
    assert_eq!(allocs, 0);
}
