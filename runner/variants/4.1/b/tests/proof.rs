use variant::Style;

#[test]
fn clamps() {
    let mut s = Style::new(4);
    assert_eq!(s.font_size(), 8);
    s.set_font_size(100);
    assert_eq!(s.font_size(), 72);
    s.set_font_size(20);
    assert_eq!(s.font_size(), 20);
}
