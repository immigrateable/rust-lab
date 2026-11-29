testkit::install_counting_allocator!();
use testkit::count_allocs;

use speed_fix::{Cue, active_count, is_song};

#[test]
fn songs_without_allocating() {
    let (r, n) = count_allocs(|| {
        (
            is_song("Song"),
            is_song("SONG"),
            is_song("songs"),
            is_song("sfx"),
        )
    });
    assert_eq!(r, (true, true, false, false));
    assert_eq!(n, 0);
}

#[test]
fn counts_without_allocating() {
    let cues: Vec<Cue> = (0..10)
        .map(|i| Cue {
            start_ms: i * 100,
            end_ms: i * 100 + 250,
            text: String::new(),
        })
        .collect();
    let (k, n) = count_allocs(|| active_count(&cues, 450));
    assert_eq!((k, n), (2, 0));
}
