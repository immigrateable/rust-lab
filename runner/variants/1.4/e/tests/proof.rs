use variant::word_lines;

#[test]
fn indexes() {
    let got = word_lines("sí no sí\nno\n\nsí");
    let pairs: Vec<(&str, Vec<usize>)> = got.into_iter().collect();
    assert_eq!(pairs, [("no", vec![1, 2]), ("sí", vec![1, 4])]);
}

#[test]
fn empty() {
    assert!(word_lines("").is_empty());
}
