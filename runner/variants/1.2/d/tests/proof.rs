testkit::install_counting_allocator!();

use variant::first_chars;

#[test]
fn counts_chars_not_bytes() {
    assert_eq!(first_chars("ñandú", 3), "ñan");
    assert_eq!(first_chars("¿qué?", 4), "¿qué");
    assert_eq!(first_chars("hola", 0), "");
}

#[test]
fn past_the_end() {
    assert_eq!(first_chars("sí", 10), "sí");
}

#[test]
fn borrowed() {
    let s = "adiós amigo";
    let (got, allocs) = testkit::count_allocs(|| first_chars(s, 5));
    assert_eq!(got, "adiós");
    assert_eq!(got.as_ptr(), s.as_ptr());
    assert_eq!(allocs, 0);
}
