#[test]
fn counts() {
    assert_eq!(variant::word_count(" a  b\tc\n"), 3);
    assert_eq!(variant::word_count(""), 0);
}
