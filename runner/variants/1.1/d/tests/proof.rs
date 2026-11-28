testkit::install_counting_allocator!();

use variant::close_with;

#[test]
fn measures_and_pushes() {
    let mut lines = vec!["Hola".to_string(), "adiós".to_string()];
    assert_eq!(close_with(&mut lines, "FIN".to_string()), 4);
    assert_eq!(lines, ["Hola", "adiós", "FIN"]);
}

#[test]
fn empty() {
    let mut lines = Vec::new();
    assert_eq!(close_with(&mut lines, "FIN".to_string()), 0);
    assert_eq!(lines, ["FIN"]);
}

#[test]
fn moves_end_in() {
    let mut lines = Vec::with_capacity(4);
    lines.push("uno".to_string());
    let end = "FIN".to_string();
    let (_, allocs) = testkit::count_allocs(|| close_with(&mut lines, end));
    assert_eq!(allocs, 0);
}
