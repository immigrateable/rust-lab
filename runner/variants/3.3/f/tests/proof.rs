use variant::merge_sorted;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn merges() {
    let d = temp_dir("merge");
    std::fs::write(d.join("a"), "ana\ncat\ncat\nzed").unwrap();
    std::fs::write(d.join("b"), "bob\ncat\ndan\n").unwrap();
    merge_sorted(&d.join("a"), &d.join("b"), &d.join("out")).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("out")).unwrap(),
        "ana\nbob\ncat\ncat\ncat\ndan\nzed\n"
    );
    std::fs::write(d.join("e"), "").unwrap();
    merge_sorted(&d.join("e"), &d.join("b"), &d.join("out")).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("out")).unwrap(),
        "bob\ncat\ndan\n"
    );
    assert!(merge_sorted(&d.join("missing"), &d.join("b"), &d.join("out")).is_err());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn large_files() {
    let d = temp_dir("merge-big");
    let evens: String = (0..50_000).map(|i| format!("{:06}\n", i * 2)).collect();
    let odds: String = (0..50_000).map(|i| format!("{:06}\n", i * 2 + 1)).collect();
    std::fs::write(d.join("e"), evens).unwrap();
    std::fs::write(d.join("o"), odds).unwrap();
    merge_sorted(&d.join("e"), &d.join("o"), &d.join("out")).unwrap();
    let all: String = (0..100_000).map(|i| format!("{i:06}\n")).collect();
    assert_eq!(std::fs::read_to_string(d.join("out")).unwrap(), all);
    std::fs::remove_dir_all(d).unwrap();
}
