testkit::install_counting_allocator!();
use testkit::count_allocs;

#[test]
fn counts() {
    let text = "Song, song! songs SONG-time";
    let (n, a) = count_allocs(|| variant::count_word(text, "song"));
    assert_eq!((n, a), (3, 0));
    assert_eq!(variant::count_word("", "x"), 0);
}
