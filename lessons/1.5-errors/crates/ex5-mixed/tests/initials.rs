testkit::install_counting_allocator!();

use err_initials::initials;

#[test]
fn accented_names() {
    assert_eq!(initials("élodie marie curie"), "ÉMC");
    assert_eq!(initials("  ñoño   oscar "), "ÑO");
}

#[test]
fn empty() {
    assert_eq!(initials(""), "");
}

#[test]
fn one_allocation() {
    let (_, n) = testkit::count_allocs(|| initials("ana bea"));
    assert_eq!(n, 1);
}
