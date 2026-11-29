use variant::parse;

#[test]
fn defaults() {
    let a = parse(&["p", "in.srt"]).unwrap();
    assert_eq!(
        (
            a.input.as_str(),
            a.speed,
            a.lang.as_str(),
            a.dry_run,
            a.verbose
        ),
        ("in.srt", 1.0, "en", false, 0)
    );
}

#[test]
fn all_given() {
    let a = parse(&[
        "p",
        "-vv",
        "--speed",
        "1.25",
        "-l",
        "de",
        "--dry-run",
        "x.vtt",
        "-v",
    ])
    .unwrap();
    assert_eq!(
        (
            a.input.as_str(),
            a.speed,
            a.lang.as_str(),
            a.dry_run,
            a.verbose
        ),
        ("x.vtt", 1.25, "de", true, 3)
    );
    assert_eq!(parse(&["p", "--lang", "fr", "a"]).unwrap().lang, "fr");
}

#[test]
fn errors() {
    assert!(parse(&["p"]).is_err());
    assert!(parse(&["p", "a", "--speed", "fast"]).is_err());
    assert!(parse(&["p", "a", "--dry-run=yes"]).is_err());
}
