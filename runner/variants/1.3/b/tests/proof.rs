use variant::{Captions, Key, press};

#[test]
fn toggle() {
    let c = press(Captions::Hidden, Key::Toggle);
    assert_eq!(c, Captions::Shown { size: 2 });
    assert_eq!(press(c, Key::Toggle), Captions::Hidden);
}

#[test]
fn size_limits() {
    assert_eq!(
        press(Captions::Shown { size: 4 }, Key::Bigger),
        Captions::Shown { size: 4 }
    );
    assert_eq!(
        press(Captions::Shown { size: 1 }, Key::Smaller),
        Captions::Shown { size: 1 }
    );
    assert_eq!(
        press(Captions::Shown { size: 2 }, Key::Bigger),
        Captions::Shown { size: 3 }
    );
}

#[test]
fn hidden_ignores_size_keys() {
    assert_eq!(press(Captions::Hidden, Key::Bigger), Captions::Hidden);
}
