use variant::{Position, css, flip};

#[test]
fn flips() {
    assert_eq!(flip(Position::Top), Position::Bottom);
    assert_eq!(flip(Position::Bottom), Position::Top);
    assert_eq!(
        flip(Position::At { x: 30, y: 90 }),
        Position::At { x: 30, y: 10 }
    );
}

#[test]
fn css_text() {
    assert_eq!(css(Position::Top), "top: 0");
    assert_eq!(css(Position::Bottom), "bottom: 0");
    assert_eq!(css(Position::At { x: 5, y: 80 }), "left: 5%; top: 80%");
}
