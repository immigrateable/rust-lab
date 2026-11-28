use variant::trim_all;

#[test]
fn trims_and_counts() {
    let mut lines = vec!["a  ".to_string(), "b".to_string(), "c\t".to_string()];
    assert_eq!(trim_all(&mut lines), 2);
    assert_eq!(lines, ["a", "b", "c"]);
}

#[test]
fn in_place() {
    let mut lines = vec!["keep me   ".to_string()];
    let ptr = lines[0].as_ptr();
    trim_all(&mut lines);
    assert_eq!(lines[0].as_ptr(), ptr, "same String, trimmed in place");
}
