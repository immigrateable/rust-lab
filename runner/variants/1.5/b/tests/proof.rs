use variant::total_ms;

#[test]
fn sums() {
    assert_eq!(total_ms(&["1500", " 500 ", "0"]), Ok(2000));
    assert_eq!(total_ms(&[]), Ok(0));
}

#[test]
fn first_bad_line_reported() {
    let e = total_ms(&["10", "x", "y"]).unwrap_err();
    assert_eq!(e.to_string(), "line 2: invalid digit found in string");
}
