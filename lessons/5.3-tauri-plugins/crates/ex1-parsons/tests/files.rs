use std::path::{Path, PathBuf};
use tperm_parsons::resolve_in;

#[test]
fn safe_names() {
    let base = Path::new("/lib");
    assert_eq!(
        resolve_in(base, "film.srt"),
        Ok(PathBuf::from("/lib/film.srt"))
    );
    assert_eq!(
        resolve_in(base, "season1/ep1.srt"),
        Ok(PathBuf::from("/lib/season1/ep1.srt"))
    );
    assert_eq!(
        resolve_in(base, "./a.srt"),
        Ok(PathBuf::from("/lib/./a.srt"))
    );
}

#[test]
fn escapes_refused() {
    let base = Path::new("/lib");
    assert_eq!(
        resolve_in(base, "/etc/hosts"),
        Err("absolute paths are not allowed".to_string())
    );
    assert_eq!(
        resolve_in(base, "../secret"),
        Err("`..` is not allowed".to_string())
    );
    assert_eq!(
        resolve_in(base, "a/../../b"),
        Err("`..` is not allowed".to_string())
    );
}
