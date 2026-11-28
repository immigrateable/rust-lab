testkit::install_counting_allocator!();

use variant::unquote;

#[test]
fn strips_pairs() {
    assert_eq!(unquote(" «hola» "), "hola");
    assert_eq!(unquote("\"¿qué?\""), "¿qué?");
    assert_eq!(unquote("\"\""), "");
}

#[test]
fn leaves_the_rest() {
    assert_eq!(unquote("\""), "\"");
    assert_eq!(unquote("«solo"), "«solo");
    assert_eq!(unquote("«mixto\""), "«mixto\"");
    assert_eq!(unquote("sin comillas"), "sin comillas");
}

#[test]
fn borrowed() {
    let s = "«adiós»";
    let (got, allocs) = testkit::count_allocs(|| unquote(s));
    assert_eq!(got, "adiós");
    assert_eq!(allocs, 0);
}
