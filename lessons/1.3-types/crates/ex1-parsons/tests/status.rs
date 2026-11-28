use types_parsons::{Mode, status};

#[test]
fn off() {
    assert_eq!(status(&Mode::Off), "off");
}

#[test]
fn ahead_shows_signed_offset() {
    assert_eq!(status(&Mode::Ahead { offset_ms: -120 }), "ahead (-120 ms)");
    assert_eq!(status(&Mode::Ahead { offset_ms: 40 }), "ahead (+40 ms)");
}

#[test]
fn live_normal_and_lagging() {
    assert_eq!(status(&Mode::Live { lag_ms: 300 }), "live");
    assert_eq!(
        status(&Mode::Live { lag_ms: 9000 }),
        "live (lagging 9000 ms)"
    );
}
