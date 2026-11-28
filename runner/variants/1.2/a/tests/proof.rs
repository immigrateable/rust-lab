testkit::install_counting_allocator!();

use variant::strip_tags;

#[test]
fn removes_tags() {
    assert_eq!(strip_tags("<i>Hola</i> amigo"), "Hola amigo");
    assert_eq!(strip_tags("<b><i>¡Sí!</i></b>"), "¡Sí!");
}

#[test]
fn no_tags() {
    assert_eq!(strip_tags("café"), "café");
}

#[test]
fn one_allocation() {
    let (_, allocs) = testkit::count_allocs(|| strip_tags("<i>uno</i> dos <b>tres</b>"));
    assert_eq!(allocs, 1);
}
