testkit::install_counting_allocator!();

use str_normalize::normalize_spaces;

#[test]
fn collapses_and_trims() {
    assert_eq!(normalize_spaces("  hola \t\n  mundo "), "hola mundo");
}

#[test]
fn already_clean() {
    assert_eq!(normalize_spaces("ya está"), "ya está");
}

#[test]
fn only_spaces() {
    assert_eq!(normalize_spaces(" \t "), "");
}

#[test]
fn one_allocation() {
    let (s, allocs) = testkit::count_allocs(|| normalize_spaces("a  b   c    d"));
    assert_eq!(s, "a b c d");
    assert_eq!(allocs, 1, "reserve the capacity once, then push");
}
