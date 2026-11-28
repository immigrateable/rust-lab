testkit::install_counting_allocator!();

use str_fill::cue_text;

#[test]
fn strips_dash_and_spaces() {
    assert_eq!(cue_text("  - ¿Hola?  "), "¿Hola?");
}

#[test]
fn no_dash() {
    assert_eq!(cue_text("Sin guion"), "Sin guion");
}

#[test]
fn dash_without_space_stays() {
    assert_eq!(cue_text("-no"), "-no");
}

#[test]
fn no_allocation() {
    let (_, allocs) = testkit::count_allocs(|| cue_text(" - x ").len());
    assert_eq!(allocs, 0);
}
