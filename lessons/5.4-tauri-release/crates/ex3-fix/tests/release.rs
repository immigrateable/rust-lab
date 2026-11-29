use tpack_fix::{is_newer, platform_key};

#[test]
fn versions() {
    assert!(is_newer("1.10.0", "1.9.3"));
    assert!(is_newer("2.0.0", "1.99.99"));
    assert!(!is_newer("1.2.3", "1.2.3"));
    assert!(!is_newer("1.2.3", "1.10.0"));
    assert!(!is_newer("garbage", "1.0.0"));
}

#[test]
fn platforms() {
    assert_eq!(platform_key("macos", "aarch64"), "darwin-aarch64");
    assert_eq!(platform_key("windows", "x86_64"), "windows-x86_64");
    assert_eq!(platform_key("linux", "x86_64"), "linux-x86_64");
}
