use own_mut_borrow::{add_suffix, push_and_count};

#[test]
fn suffix_added_in_place() {
    let mut lines = vec!["uno".to_string(), "dos".to_string()];
    let first_ptr = lines[0].as_ptr();
    add_suffix(&mut lines, "");
    assert_eq!(
        lines[0].as_ptr(),
        first_ptr,
        "same String, changed in place"
    );
    add_suffix(&mut lines, ".");
    assert_eq!(lines, ["uno.", "dos."]);
}

#[test]
fn push_returns_new_length() {
    let mut list = vec!["a".to_string()];
    assert_eq!(push_and_count(&mut list, "b".to_string()), 2);
    assert_eq!(list, ["a", "b"]);
}

#[test]
fn push_into_empty() {
    let mut list = Vec::new();
    assert_eq!(push_and_count(&mut list, "first".to_string()), 1);
}
