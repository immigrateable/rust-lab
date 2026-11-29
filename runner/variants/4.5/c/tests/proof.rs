testkit::install_counting_allocator!();
use testkit::count_allocs;

#[test]
fn one_allocation() {
    let texts = ["first line", "second", "é"];
    let (s, n) = count_allocs(|| variant::join_lines(&texts));
    assert_eq!(s, "first line\nsecond\né");
    assert_eq!(n, 1);
    let (s, n) = count_allocs(|| variant::join_lines(&[]));
    assert_eq!((s.as_str(), n), ("", 0));
}
