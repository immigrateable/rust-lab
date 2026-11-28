testkit::install_counting_allocator!();

use own_parsons::total_len;

#[test]
fn counts_bytes() {
    let lines = vec!["hola".to_string(), "adiós".to_string()];
    assert_eq!(total_len(&lines), 10, "\"adiós\" is 6 bytes: ó takes 2");
    assert_eq!(lines.len(), 2, "caller still owns the lines");
}

#[test]
fn empty() {
    assert_eq!(total_len(&[]), 0);
}

#[test]
fn allocates_nothing() {
    let lines = vec!["a".to_string(), "bc".to_string()];
    let (n, allocs) = testkit::count_allocs(|| total_len(&lines));
    assert_eq!(n, 3);
    assert_eq!(allocs, 0, "reading should not allocate");
}
