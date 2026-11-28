use variant::{Frames, frame_at};

#[test]
fn yields_frames() {
    assert_eq!(
        Frames::new(4, 1_000).collect::<Vec<_>>(),
        [(0, 0), (1, 250), (2, 500), (3, 750)]
    );
    assert_eq!(
        Frames::new(3, 1_000).map(|(_, ms)| ms).collect::<Vec<_>>(),
        [0, 333, 666]
    );
    assert_eq!(Frames::new(30, 1_000).count(), 30);
    assert_eq!(Frames::new(25, 0).next(), None);
}

#[test]
fn finished_stays_finished() {
    let mut f = Frames::new(1, 2_000);
    assert_eq!(
        (f.next(), f.next(), f.next(), f.next()),
        (Some((0, 0)), Some((1, 1_000)), None, None)
    );
}

#[test]
fn frame_on_screen() {
    assert_eq!(frame_at(4, 1_000, 0), Some(0));
    assert_eq!(frame_at(4, 1_000, 499), Some(1));
    assert_eq!(frame_at(4, 1_000, 500), Some(2));
    assert_eq!(frame_at(4, 1_000, 999), Some(3));
    assert_eq!(frame_at(4, 1_000, 1_000), None);
}
