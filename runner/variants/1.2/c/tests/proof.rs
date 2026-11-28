testkit::install_counting_allocator!();

use variant::split_speaker;

#[test]
fn with_speaker() {
    assert_eq!(split_speaker(" JOSÉ:  ¿Listo? "), (Some("JOSÉ"), "¿Listo?"));
}

#[test]
fn without_speaker() {
    assert_eq!(split_speaker("  solo texto "), (None, "solo texto"));
    assert_eq!(split_speaker(" : vacío"), (None, ": vacío"));
}

#[test]
fn no_allocation() {
    let (_, allocs) = testkit::count_allocs(|| split_speaker("ANA: hola").1.len());
    assert_eq!(allocs, 0);
}
