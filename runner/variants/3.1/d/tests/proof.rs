#[test]
fn enabled_matches_the_build() {
    let full = cfg!(feature = "full");
    let mut want = Vec::new();
    if full || cfg!(feature = "json") {
        want.push("json");
    }
    if full || cfg!(feature = "stats") {
        want.push("stats");
    }
    assert_eq!(variant::enabled(), want);
}

#[cfg(feature = "full")]
#[test]
fn full_gives_both() {
    assert_eq!(variant::enabled(), ["json", "stats"]);
}

#[cfg(not(any(feature = "json", feature = "stats", feature = "full")))]
#[test]
fn default_has_none() {
    assert!(variant::enabled().is_empty());
}
