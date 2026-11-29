use variant::rename_ext;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn renames_and_skips() {
    let d = temp_dir("rename");
    for p in ["a.txt", "b.txt", "c.srt", "keep.txt", "keep.srt"] {
        std::fs::write(d.join(p), p).unwrap();
    }
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub/x.txt"), "").unwrap();
    assert_eq!(rename_ext(&d, "txt", "srt").unwrap(), 2);
    assert_eq!(std::fs::read_to_string(d.join("a.srt")).unwrap(), "a.txt");
    assert!(d.join("keep.txt").exists());
    assert_eq!(
        std::fs::read_to_string(d.join("keep.srt")).unwrap(),
        "keep.srt"
    );
    assert!(d.join("sub/x.txt").exists());
    assert_eq!(rename_ext(&d, "txt", "srt").unwrap(), 0);
    std::fs::remove_dir_all(&d).unwrap();
    assert!(rename_ext(&d, "txt", "srt").is_err());
}
