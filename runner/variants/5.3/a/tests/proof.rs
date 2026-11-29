fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

use variant::confine;

#[test]
fn follows_links() {
    let d = temp_dir("v53a");
    std::fs::create_dir_all(d.join("lib/sub")).unwrap();
    std::fs::write(d.join("lib/sub/a.srt"), "x").unwrap();
    std::fs::write(d.join("secret"), "s").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(d.join("secret"), d.join("lib/link")).unwrap();
    let lib = d.join("lib");
    assert_eq!(
        confine(&lib, "sub/a.srt"),
        Ok(lib.canonicalize().unwrap().join("sub/a.srt"))
    );
    assert_eq!(
        confine(&lib, "sub/../sub/a.srt").map(|p| p.ends_with("a.srt")),
        Ok(true)
    );
    assert_eq!(confine(&lib, "../secret"), Err("outside"));
    assert_eq!(
        confine(&lib, d.join("secret").to_str().unwrap()),
        Err("outside")
    );
    #[cfg(unix)]
    assert_eq!(confine(&lib, "link"), Err("outside"));
    assert_eq!(confine(&lib, "none"), Err("missing"));
    std::fs::remove_dir_all(d).unwrap();
}
