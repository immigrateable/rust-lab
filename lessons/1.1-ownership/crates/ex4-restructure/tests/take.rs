use own_restructure::take_long;

fn sample() -> Vec<String> {
    ["hi", "a longer line", "ok", "another long one"]
        .into_iter()
        .map(String::from)
        .collect()
}

#[test]
fn splits_in_order() {
    let mut lines = sample();
    let long = take_long(&mut lines, 5);
    assert_eq!(long, ["a longer line", "another long one"]);
    assert_eq!(lines, ["hi", "ok"]);
}

#[test]
fn moves_without_copying() {
    let mut lines = sample();
    let long_ptr = lines[1].as_ptr();
    let short_ptr = lines[2].as_ptr();
    let long = take_long(&mut lines, 5);
    assert_eq!(
        long[0].as_ptr(),
        long_ptr,
        "long line must be moved, not copied"
    );
    assert_eq!(
        lines[1].as_ptr(),
        short_ptr,
        "short line must stay the same String"
    );
}

#[test]
fn nothing_long() {
    let mut lines = sample();
    assert!(take_long(&mut lines, 100).is_empty());
    assert_eq!(lines.len(), 4);
}
