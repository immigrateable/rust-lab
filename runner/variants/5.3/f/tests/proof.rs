use variant::allowed;

const AD: &str = "/Users/ana/Library/RustDub";
const HOME: &str = "/Users/ana";

#[test]
fn scopes() {
    let pats = ["$APPDATA/subs/*.srt", "$HOME/Movies/**", "/tmp/rustdub/*"];
    assert!(allowed(
        &pats,
        AD,
        HOME,
        "/Users/ana/Library/RustDub/subs/a.srt"
    ));
    assert!(!allowed(
        &pats,
        AD,
        HOME,
        "/Users/ana/Library/RustDub/subs/a.vtt"
    ));
    assert!(!allowed(
        &pats,
        AD,
        HOME,
        "/Users/ana/Library/RustDub/subs/x/a.srt"
    ));
    assert!(allowed(
        &pats,
        AD,
        HOME,
        "/Users/ana/Movies/2024/film/a.srt"
    ));
    assert!(allowed(&pats, AD, HOME, "/Users/ana/Movies"));
    assert!(allowed(&pats, AD, HOME, "/tmp/rustdub/x"));
    assert!(!allowed(&pats, AD, HOME, "/tmp/rustdub/x/y"));
    assert!(!allowed(&pats, AD, HOME, "/Users/ana/Movies/../.ssh/id"));
    assert!(!allowed(&[], AD, HOME, "/tmp/rustdub/x"));
}
