use gen_parsons::largest;

#[test]
fn numbers_and_text() {
    assert_eq!(largest(&[3, 9, 4]), Some(&9));
    assert_eq!(largest(&["kiwi", "pera", "fresa"]), Some(&"pera"));
    assert_eq!(largest(&[1.5, -2.0]), Some(&1.5));
}

#[test]
fn empty() {
    assert_eq!(largest::<u8>(&[]), None);
}
