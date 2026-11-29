use variant::{Color, paint};

#[test]
fn paint_matches_the_build() {
    if cfg!(feature = "plain") {
        assert_eq!(paint("ok", Color::Green), "ok");
        assert_eq!(paint("no", Color::Red), "no");
    } else {
        assert_eq!(paint("ok", Color::Green), "\x1b[32mok\x1b[0m");
        assert_eq!(paint("no", Color::Red), "\x1b[31mno\x1b[0m");
    }
}
