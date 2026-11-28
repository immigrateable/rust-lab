use variant::replace_first;

#[test]
fn swaps_without_copying() {
    let mut lines = vec!["old".to_string(), "two".to_string()];
    let old_ptr = lines[0].as_ptr();
    let new = "new".to_string();
    let new_ptr = new.as_ptr();
    let got = replace_first(&mut lines, new).expect("non-empty");
    assert_eq!(got.as_ptr(), old_ptr, "old line moved out, not copied");
    assert_eq!(lines[0].as_ptr(), new_ptr, "new line moved in, not copied");
    assert_eq!(lines, ["new", "two"]);
}

#[test]
fn empty_is_none() {
    let mut lines: Vec<String> = Vec::new();
    assert_eq!(replace_first(&mut lines, "x".to_string()), None);
}
