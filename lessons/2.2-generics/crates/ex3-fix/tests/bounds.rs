use gen_bounds::{count_distinct, join_all};

#[test]
fn joins() {
    assert_eq!(join_all(&[1, 2, 3], "-"), "1-2-3");
    assert_eq!(join_all(&["sí", "no"], ", "), "sí, no");
    assert_eq!(join_all::<u8>(&[], ","), "");
}

#[test]
fn distinct() {
    assert_eq!(count_distinct(&["a", "b", "a"]), 2);
    assert_eq!(count_distinct(&[7, 7, 7]), 1);
    assert_eq!(count_distinct::<char>(&[]), 0);
}
