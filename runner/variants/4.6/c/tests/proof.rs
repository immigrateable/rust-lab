use variant::host_permissions;

#[test]
fn patterns() {
    let urls = [
        "https://www.youtube.com/watch?v=1",
        "https://www.YouTube.com/",
        "http://example.com:8080/a#b",
        "file:///tmp/x.html",
        "https://www.youtube.com",
        "nope",
        "https://",
    ];
    assert_eq!(
        host_permissions(&urls),
        ["http://example.com:8080/*", "https://www.youtube.com/*"]
    );
    assert!(host_permissions(&[]).is_empty());
}
