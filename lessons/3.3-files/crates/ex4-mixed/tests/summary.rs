use files_mixed::summarize;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn writes_the_summary() {
    let dir = temp_dir("sum-ok");
    std::fs::write(dir.join("b.srt"), "1\nx\nhi\n\n2\nx\nbye\n").unwrap();
    std::fs::write(dir.join("a.srt"), "\n\n1\nx\nonly\n").unwrap();
    std::fs::write(dir.join("c.vtt"), "WEBVTT\n").unwrap();
    let out = dir.join("out/nested");
    assert_eq!(summarize(&dir, &out).unwrap(), 2);
    assert_eq!(
        std::fs::read_to_string(out.join("summary.tsv")).unwrap(),
        "a.srt\t1\nb.srt\t2\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_folder_names_the_path() {
    let dir = temp_dir("sum-missing");
    let missing = dir.join("nope");
    let err = summarize(&missing, &dir).unwrap_err();
    assert_eq!(err.path, missing);
    assert_eq!(err.source.kind(), std::io::ErrorKind::NotFound);
    assert!(
        err.to_string()
            .starts_with(&format!("{}: ", missing.display())),
        "{err}"
    );
    let as_error: &dyn std::error::Error = &err;
    assert!(as_error.to_string().contains("nope"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bad_output_folder_names_it() {
    let dir = temp_dir("sum-badout");
    std::fs::write(dir.join("a.srt"), "1\nx\nhi\n").unwrap();
    let blocker = dir.join("file");
    std::fs::write(&blocker, "").unwrap();
    let err = summarize(&dir, &blocker.join("sub")).unwrap_err();
    assert_eq!(err.path, blocker.join("sub"));
    std::fs::remove_dir_all(dir).unwrap();
}
