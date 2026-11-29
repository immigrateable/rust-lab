testkit::install_counting_allocator!();
use testkit::count_allocs;

#[test]
fn trims_in_place() {
    let mut v = vec![
        "  hi  ".to_string(),
        "x".to_string(),
        " \t ".to_string(),
        "é ".to_string(),
    ];
    let ((), n) = count_allocs(|| variant::trim_all(&mut v));
    assert_eq!(v, ["hi", "x", "", "é"]);
    assert_eq!(n, 0);
}
