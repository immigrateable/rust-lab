use variant::targets_for;

#[test]
fn targets() {
    assert_eq!(
        targets_for(&["dmg", "msi", "appimage"], "macos"),
        Ok(vec!["dmg"])
    );
    assert_eq!(
        targets_for(&["dmg", "msi", "appimage"], "linux"),
        Ok(vec!["appimage"])
    );
    assert_eq!(
        targets_for(&["nsis", "all"], "windows"),
        Ok(vec!["nsis", "msi"])
    );
    assert_eq!(
        targets_for(&["all"], "linux"),
        Ok(vec!["deb", "rpm", "appimage"])
    );
    assert_eq!(
        targets_for(&["dmg", "exe"], "macos"),
        Err("unknown target exe".to_string())
    );
    assert_eq!(
        targets_for(&["dmg"], "beos"),
        Err("unknown os beos".to_string())
    );
}
