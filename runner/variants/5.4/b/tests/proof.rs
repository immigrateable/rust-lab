use variant::check_identifier;

#[test]
fn identifiers() {
    assert_eq!(check_identifier("com.multiaki.subdesk"), Ok(()));
    assert_eq!(check_identifier("io.rust-dub.app2"), Ok(()));
    assert_eq!(check_identifier(&"a.".repeat(128)), Err("too long"));
    assert_eq!(check_identifier("subdesk"), Err("needs at least two parts"));
    assert_eq!(check_identifier("com..x"), Err("empty part"));
    assert_eq!(check_identifier("com.sub desk"), Err("bad character"));
    assert_eq!(
        check_identifier("com.2fast"),
        Err("part must start with a letter")
    );
    assert_eq!(
        check_identifier("com.multiaki.app"),
        Err("must not end in .app")
    );
}
