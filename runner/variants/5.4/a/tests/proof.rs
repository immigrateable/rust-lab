use variant::Version;

fn v(s: &str) -> Version {
    Version::parse(s).unwrap_or_else(|| panic!("{s}"))
}

#[test]
fn orders() {
    let sorted = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
        "1.2.0",
        "1.10.0",
    ];
    for w in sorted.windows(2) {
        assert!(v(w[0]) < v(w[1]), "{} < {}", w[0], w[1]);
    }
    assert_eq!(v("1.2.3"), v("1.2.3"));
    for bad in ["1.2", "1.2.3-", "1.2.3-a..b", "x.2.3", "1.2.3.4"] {
        assert!(Version::parse(bad).is_none(), "{bad}");
    }
}
