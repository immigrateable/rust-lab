use variant::{Part, bump};

#[test]
fn bumps() {
    assert_eq!(bump("1.2", Part::Patch).as_deref(), Ok("1.2.1"));
    assert_eq!(bump("1.9.9.4", Part::Minor).as_deref(), Ok("1.10.0"));
    assert_eq!(bump("0.1.7", Part::Major).as_deref(), Ok("1.0.0"));
    assert_eq!(bump("3", Part::Minor).as_deref(), Ok("3.1.0"));
}

#[test]
fn rejects() {
    for v in ["", "1.", "01.2", "1.2.3.4.5", "a", "65536", "1.-2"] {
        assert_eq!(bump(v, Part::Patch), Err("bad version"), "{v}");
    }
    assert_eq!(bump("1.65535", Part::Minor), Err("too big"));
}
