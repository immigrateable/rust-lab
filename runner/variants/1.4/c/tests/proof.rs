use variant::per_minute;

#[test]
fn counts_per_minute_in_order() {
    let got: Vec<(u32, usize)> = per_minute(&[125, 3, 59, 60, 130]).into_iter().collect();
    assert_eq!(got, [(0, 2), (1, 1), (2, 2)]);
}

#[test]
fn empty() {
    assert!(per_minute(&[]).is_empty());
}
