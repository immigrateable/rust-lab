use variant::notes_between;

#[test]
fn notes() {
    let json = r#"[{"version":"1.9.0","notes":"a"},{"version":"1.10.0","notes":"b"},{"version":"1.8.0","notes":"old"},{"version":"x","notes":"skip"},{"version":"2.0.0","notes":"c"}]"#;
    assert_eq!(
        notes_between(json, "1.8.0").unwrap(),
        ["2.0.0: c", "1.10.0: b", "1.9.0: a"]
    );
    assert!(notes_between(json, "2.0.0").unwrap().is_empty());
    assert!(notes_between("{", "1.0.0").is_err());
}
