use files_fill::{out_path, subtitle_files};
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn swaps_extension() {
    assert_eq!(
        out_path(Path::new("film/a.srt"), "vtt"),
        PathBuf::from("film/a.vtt")
    );
    assert_eq!(out_path(Path::new("b"), "srt"), PathBuf::from("b.srt"));
}

#[test]
fn lists_subtitles_sorted() {
    let dir = temp_dir("list-subs");
    for name in ["c.vtt", "a.srt", "notes.txt", "b.srt"] {
        std::fs::write(dir.join(name), "x").unwrap();
    }
    std::fs::create_dir(dir.join("d.srt")).unwrap();
    let found = subtitle_files(&dir).unwrap();
    assert_eq!(
        found,
        [dir.join("a.srt"), dir.join("b.srt"), dir.join("c.vtt")]
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(subtitle_files(&dir).is_err());
}
