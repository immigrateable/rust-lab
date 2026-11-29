use variant::font_px;

#[test]
fn sizes() {
    assert_eq!(font_px(720), 36);
    assert_eq!(font_px(100), 12);
    assert_eq!(font_px(2160), 48);
    assert_eq!(font_px(530), 27);
}
