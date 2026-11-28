testkit::install_counting_allocator!();

use str_parsons::first_word;

#[test]
fn two_words() {
    assert_eq!(first_word("hola mundo"), "hola");
}

#[test]
fn non_ascii_one_word() {
    assert_eq!(first_word("única"), "única");
}

#[test]
fn accented_then_space() {
    assert_eq!(first_word("señor García"), "señor");
}

#[test]
fn borrowed_not_copied() {
    let text = "dub night";
    let (w, allocs) = testkit::count_allocs(|| first_word(text));
    assert_eq!(w.as_ptr(), text.as_ptr());
    assert_eq!(allocs, 0);
}
