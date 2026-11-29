use variant::matches;

#[test]
fn patterns() {
    assert!(matches(
        "https://www.youtube.com/*",
        "https://www.youtube.com/watch?v=1"
    ));
    assert!(matches(
        "https://www.youtube.com/*",
        "https://WWW.youtube.com/"
    ));
    assert!(!matches(
        "https://www.youtube.com/*",
        "http://www.youtube.com/"
    ));
    assert!(matches("*://*.example.com/*", "http://example.com/a"));
    assert!(matches("*://*.example.com/*", "https://a.b.example.com/"));
    assert!(!matches("*://*.example.com/*", "https://badexample.com/"));
    assert!(!matches("*://*/*", "file:///x"));
    assert!(matches("https://*/watch*", "https://x.org/watch?v=2"));
    assert!(!matches("https://*/watch*", "https://x.org/live"));
    assert!(matches("https://a.com/x*y", "https://a.com/x123y"));
    assert!(!matches("https://a.com/x*y", "https://a.com/x123"));
    assert!(!matches("youtube.com", "https://youtube.com/"));
    assert!(!matches("ftp://a.com/*", "ftp://a.com/x"));
}
