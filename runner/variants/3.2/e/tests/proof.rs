use variant::parse;

#[test]
fn files_and_excludes() {
    let a = parse(&[
        "merge",
        "a.srt",
        "--exclude",
        "um",
        "b.srt",
        "--exclude",
        "uh",
    ])
    .unwrap();
    assert_eq!(a.files, ["a.srt", "b.srt"]);
    assert_eq!(a.exclude, ["um", "uh"]);
    assert!(parse(&["merge", "x"]).unwrap().exclude.is_empty());
}

#[test]
fn after_double_dash() {
    let a = parse(&["merge", "a", "--", "--exclude", "-b"]).unwrap();
    assert_eq!(a.files, ["a", "--exclude", "-b"]);
    assert!(a.exclude.is_empty());
}

#[test]
fn needs_a_file() {
    assert!(parse(&["merge"]).is_err());
    assert!(parse(&["merge", "--exclude", "um"]).is_err());
}
