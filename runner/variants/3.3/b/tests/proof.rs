use variant::find_files;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn walks_subfolders() {
    let d = temp_dir("find-walk");
    for p in ["b.srt", "a/x.srt", "a/deep/y.srt", "a/deep/z.vtt", "c.txt"] {
        let path = d.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
    std::fs::create_dir_all(d.join("empty.srt")).unwrap();
    assert_eq!(
        find_files(&d, "srt").unwrap(),
        [d.join("a/deep/y.srt"), d.join("a/x.srt"), d.join("b.srt")]
    );
    assert_eq!(find_files(&d, "vtt").unwrap(), [d.join("a/deep/z.vtt")]);
    assert!(find_files(&d, "ass").unwrap().is_empty());
    std::fs::remove_dir_all(&d).unwrap();
    assert!(find_files(&d, "srt").is_err());
}
