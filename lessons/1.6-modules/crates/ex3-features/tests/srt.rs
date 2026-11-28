#[test]
fn srt_always_available() {
    assert_eq!(mod_features::srt::arrow(), " --> ");
}
