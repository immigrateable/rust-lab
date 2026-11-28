testkit::install_counting_allocator!();

use variant::initials;

#[test]
fn letters() {
    assert_eq!(initials("ana maría lópez"), "AML");
    assert_eq!(initials("  élodie  "), "É");
    assert_eq!(initials(""), "");
}

#[test]
fn one_allocation() {
    let (got, allocs) = testkit::count_allocs(|| initials("juan pablo ñúñez díaz"));
    assert_eq!(got, "JPÑD");
    assert_eq!(allocs, 1);
}
