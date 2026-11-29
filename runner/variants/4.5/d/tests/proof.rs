testkit::install_counting_allocator!();
use testkit::count_allocs;

#[test]
fn sums() {
    let (s, n) = count_allocs(|| variant::sum_times("100, 250,x,5,"));
    assert_eq!((s, n), (355, 0));
    assert_eq!(variant::sum_times(""), 0);
}
