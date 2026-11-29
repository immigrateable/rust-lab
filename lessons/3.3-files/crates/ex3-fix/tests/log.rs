use files_fix::{append_line, read_log};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn missing_log_is_empty() {
    let dir = temp_dir("log-missing");
    assert!(read_log(&dir.join("none.log")).unwrap().is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn appends_and_reads() {
    let dir = temp_dir("log-append");
    let p = dir.join("run.log");
    append_line(&p, "first").unwrap();
    append_line(&p, "second").unwrap();
    assert_eq!(read_log(&p).unwrap(), ["first", "second"]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn other_errors_come_back() {
    let dir = temp_dir("log-dir");
    assert!(read_log(&dir).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
