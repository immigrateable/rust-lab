#![cfg(feature = "vtt")]

#[test]
fn vtt_with_feature() {
    assert_eq!(mod_features::vtt::header(), "WEBVTT");
}
