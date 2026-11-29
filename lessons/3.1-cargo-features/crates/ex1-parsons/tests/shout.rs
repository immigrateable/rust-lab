#[test]
fn shout_matches_the_build() {
    let want = if cfg!(feature = "loud") {
        "HI THERE"
    } else {
        "hi there"
    };
    assert_eq!(feat_parsons::shout("hi there"), want);
}
